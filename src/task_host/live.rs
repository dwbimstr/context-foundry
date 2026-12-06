//! One bounded read from the existing HTTP MCP owner before each model request.
//! No stale fallback, transcript ingestion, additional owner or database handle.
use super::{Packet, invalid};
use crate::FResult;
use rmcp::{
    ServiceExt,
    model::CallToolRequestParams,
    service::RunningService,
    transport::{
        StreamableHttpClientTransport, streamable_http_client::StreamableHttpClientTransportConfig,
    },
};
use serde::Deserialize;
use serde_json::json;
use std::time::Duration;
use tokio::sync::Mutex;

#[derive(Clone, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Config {
    pub url: String,
    pub token_env: String,
}
impl Config {
    pub fn validate(&self) -> FResult<()> {
        let url = reqwest::Url::parse(&self.url).map_err(|_| invalid())?;
        let mut name = self.token_env.bytes();
        if url.scheme() != "http"
            || url.host_str() != Some("127.0.0.1")
            || url.port().is_none_or(|p| p == 0)
            || url.path() != "/mcp"
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
            || self.url.len() > 256
            || self.token_env.len() > 256
            || !name
                .next()
                .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
            || !name.all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Err(invalid());
        }
        Ok(())
    }
}
impl Config {
    pub(crate) fn credentials(&self) -> FResult<(String, reqwest::Client)> {
        self.validate()?;
        let token = std::env::var(&self.token_env).map_err(|_| invalid())?;
        if token.is_empty() || token.len() > 4096 || !token.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(invalid());
        }
        let http = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(2))
            .build()
            .map_err(|_| invalid())?;

        Ok((token, http))
    }
    pub(crate) async fn connect(
        &self,
        token: &str,
        http: &reqwest::Client,
    ) -> FResult<RunningService<rmcp::RoleClient, ()>> {
        self.connect_as(token, http, false).await
    }
    /// [`Self::connect`] for a terminal read: every request carries the
    /// terminal-route header. Hosts and the stdio bridge use `connect`.
    pub(crate) async fn connect_terminal(
        &self,
        token: &str,
        http: &reqwest::Client,
    ) -> FResult<RunningService<rmcp::RoleClient, ()>> {
        self.connect_as(token, http, true).await
    }
    async fn connect_as(
        &self,
        token: &str,
        http: &reqwest::Client,
        terminal: bool,
    ) -> FResult<RunningService<rmcp::RoleClient, ()>> {
        let mut config = StreamableHttpClientTransportConfig::with_uri(self.url.clone())
            .auth_header(token.to_owned());
        if terminal {
            config.custom_headers.insert(
                http::HeaderName::from_static(crate::shared_owner::ROUTE_HEADER),
                http::HeaderValue::from_static(crate::shared_owner::TERMINAL_ROUTE),
            );
        }
        config.max_concurrent_requests = 1;
        config.control_request_timeout = Duration::from_secs(2);
        config.session_recovery_timeout = Duration::from_secs(2);
        // Our owner sends bounded SSE tool replies. JSON initialization
        // replies are trusted owner protocol metadata, never provider data.
        config.max_sse_event_size = 2 * super::MAX_PACKET_BYTES;
        let transport = StreamableHttpClientTransport::with_client(http.clone(), config);

        ().serve(transport).await.map_err(|_| invalid())
    }
}
struct State {
    client: Option<RunningService<rmcp::RoleClient, ()>>,
    revision: u64,
}
pub(crate) struct Owner {
    config: Config,
    token: String,
    http: reqwest::Client,
    state: Mutex<State>,
}
impl Owner {
    pub fn new(config: Config, anchor: &Packet) -> FResult<Self> {
        let (token, http) = config.credentials()?;
        Ok(Self {
            config,
            token,
            http,
            state: Mutex::new(State {
                client: None,
                revision: anchor.view["revision"].as_u64().ok_or_else(invalid)?,
            }),
        })
    }
    pub async fn resolve(&self, anchor: &Packet) -> FResult<Packet> {
        let mut state = self.state.lock().await;
        // Own the SDK service for the duration of this read. Cancellation of
        // this future drops it too, so a shorter gateway deadline cannot leave
        // an outstanding read attached to the next request's session.
        let mut client = state.client.take();
        let result = tokio::time::timeout(Duration::from_secs(5), async {
            if client.is_none() {
                client = Some(self.config.connect(&self.token, &self.http).await?);
            }
            let args = json!({"workspace_id":anchor.view["workspace_id"],
                "task_id":anchor.view["task_id"],"command":{"op":"render","max_bytes":262144}});
            let reply = client
                .as_ref()
                .unwrap()
                .call_tool(
                    CallToolRequestParams::new("task_context")
                        .with_arguments(args.as_object().unwrap().clone()),
                )
                .await
                .map_err(|_| invalid())?;
            if reply.is_error == Some(true) || reply.content.len() != 1 {
                return Err(invalid());
            }
            let text = reply.content[0].as_text().ok_or_else(invalid)?;
            if text.text.len() > 262144 {
                return Err(invalid());
            }
            let mut view: serde_json::Value =
                serde_json::from_str(&text.text).map_err(|_| invalid())?;
            plain_links(&mut view);
            if view["workspace_id"] != anchor.view["workspace_id"]
                || view["task_id"] != anchor.view["task_id"]
                || view["revision"].as_u64().is_none_or(|r| r < state.revision)
            {
                return Err(invalid());
            }
            let packet = Packet::new(
                view,
                anchor.entry_id.clone(),
                anchor.tool_call_id.clone(),
                anchor.original_sha256.clone(),
                anchor.max_request_bytes,
            )?;
            state.revision = packet.view["revision"].as_u64().unwrap();
            Ok(packet)
        })
        .await
        .unwrap_or_else(|_| Err(invalid()));
        if result.is_ok() {
            state.client = client;
        } else {
            // Drop cancels the SDK service. Retry establishes a new owner session;
            // a failed/expired owner never authorizes the frozen startup snapshot.
            drop(client);
        }
        result
    }
}
/// `render` adds display detail to a link that is not fresh or was
/// re-confirmed. The packet is digested and metered against the anchor's
/// allowance, so it keeps what `export_host` carries: handle and status.
/// The marker for detail that did not fit describes detail the packet never has.
fn plain_links(view: &mut serde_json::Value) {
    if let Some(view) = view.as_object_mut() {
        view.remove("link_detail");
    }
    let entries = view.get_mut("entries").and_then(|e| e.as_array_mut());
    for entry in entries.into_iter().flatten() {
        let links = entry.get_mut("source_links").and_then(|l| l.as_array_mut());
        for link in links.into_iter().flatten() {
            if let Some(link) = link.as_object_mut() {
                link.retain(|key, _| key == "handle" || key == "status");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_resolved_view_keeps_the_links_an_export_digests() {
        let view = |links: serde_json::Value| {
            json!({"workspace_id":"w","task_id":"t","revision":3,"boundary":"foundry_task_context",
                "host_application":"unknown","title":"T","entries":[
                {"id":"output","kind":"observation","representation":"caller_summary","text":"s",
                    "sha256":"0".repeat(64),"source_links":[]},
                {"id":"rule","kind":"decision","representation":"original","text":"r",
                    "sha256":"1".repeat(64),"source_links":links}]})
        };
        let exported = view(json!([
            {"handle":"a.rs#9-12@h.w","status":"stale"},
            {"handle":"b.rs#0-3@h.w","status":"fresh"}
        ]));
        let mut rendered = view(json!([
            {"handle":"a.rs#9-12@h.w","status":"stale","bytes":"moved",
                "current_handle":"a.rs#20-23@i.w","lines":{"current":"3-3"}},
            {"handle":"b.rs#0-3@h.w","status":"fresh","cited":"b.rs#5-8@g.w",
                "confirmed_by":"Records lead","confirmed_revision":2,"basis":"identical_bytes"}
        ]));
        // A view too large for its detail marks the cut; an export has no detail.
        rendered["link_detail"] = json!("omitted_for_max_bytes");
        assert_ne!(rendered, exported);
        plain_links(&mut rendered);
        assert_eq!(rendered, exported);
        let packet = |view| Packet::new(view, "output".into(), "call".into(), "0".repeat(64), 4096);
        assert_eq!(
            packet(rendered).unwrap().view_sha256,
            packet(exported).unwrap().view_sha256
        );
        // A reply that is not a view is left for the packet checks to refuse.
        let mut odd = json!({"entries":[7,{"source_links":"x"},{"source_links":[null]}]});
        let same = odd.clone();
        plain_links(&mut odd);
        assert_eq!(odd, same);
    }
    #[test]
    fn owner_admission_requires_an_exact_local_endpoint_and_named_credential() {
        let valid = Config {
            url: "http://127.0.0.1:9633/mcp".into(),
            token_env: "FOUNDRY_MCP_TOKEN".into(),
        };
        valid.validate().unwrap();
        for url in [
            "https://example.com/mcp",
            "http://localhost:9633/mcp",
            "http://127.0.0.1:9633/mcp?secret=x",
            "http://user@127.0.0.1:9633/mcp",
            "http://127.0.0.1:0/mcp",
            "http://127.0.0.1:9633/other",
        ] {
            assert!(
                Config {
                    url: url.into(),
                    ..valid.clone()
                }
                .validate()
                .is_err(),
                "{url}"
            );
        }
        assert!(
            Config {
                token_env: "not a name".into(),
                ..valid
            }
            .validate()
            .is_err()
        );
    }
}
