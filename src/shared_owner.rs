//! Explicit terminal reads through the local MCP owner. Credentials stay in the environment.
use crate::{Engine, FResult, FoundryError, task_host::live::Config};
use rmcp::{RoleClient, model::CallToolRequestParams, service::RunningService};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fs,
    io::{Read, Write},
    net::SocketAddr,
    path::{Path, PathBuf},
    time::Duration,
};

const FILE: &str = ".foundry-owner-v1.json";
/// A terminal read through the owner says so in this request header. The
/// stdio bridge forwards tool calls only, so a bridged host cannot send it,
/// and a chat model chooses tool arguments, never headers.
pub(crate) const ROUTE_HEADER: &str = "x-foundry-route";
pub(crate) const TERMINAL_ROUTE: &str = "terminal";
fn invalid(s: &str) -> FoundryError {
    FoundryError::InvalidArgument(s.into())
}
/// A record copied with the store from another location. Starting this store's
/// owner replaces it.
const FOREIGN: &str = "owner metadata belongs to another store location: it was copied with this store; starting this store's owner with --advertise-owner replaces it";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    v: u8,
    instance: uuid::Uuid,
    pid: u32,
    root: PathBuf,
    location: String,
    endpoint: Config,
}
pub(crate) struct Advertisement {
    path: PathBuf,
    instance: uuid::Uuid,
}
impl Record {
    /// The record a server published in `store`. A store without one is
    /// `owner_unadvertised`, the usual reason a shared read cannot start; a
    /// record that exists but is not a valid private one keeps its refusal.
    fn load(store: &Path) -> FResult<Self> {
        let absent = |error: std::io::Error, absent: FoundryError| match error.kind() {
            std::io::ErrorKind::NotFound => absent,
            _ => error.into(),
        };
        let store = store
            .canonicalize()
            .map_err(|e| absent(e, FoundryError::StoreNotFound))?;
        let path = store.join(FILE);
        let mut opts = fs::OpenOptions::new();
        opts.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
        }
        let file = opts
            .open(&path)
            .map_err(|e| absent(e, FoundryError::OwnerUnadvertised))?;
        let meta = file.metadata()?;
        if !meta.is_file() || meta.len() > 8192 {
            return Err(invalid("invalid owner metadata"));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if meta.mode() & 0o077 != 0 || meta.uid() != unsafe { libc::geteuid() } {
                return Err(invalid(
                    "owner metadata must be private and owned by this user",
                ));
            }
        }
        let mut bytes = Vec::new();
        file.take(8193).read_to_end(&mut bytes)?;
        let row: Self = serde_json::from_slice(&bytes)?;
        if row.v != 1 {
            return Err(invalid("invalid owner metadata"));
        }
        if !row.names(&store) {
            return Err(invalid(FOREIGN));
        }
        row.endpoint.validate()?;
        Ok(row)
    }

    /// The record was published for the store at canonical path `store`.
    fn names(&self, store: &Path) -> bool {
        self.location == crate::digest(store.as_os_str().as_encoded_bytes())
    }
}
impl Advertisement {
    pub(crate) fn publish(
        store: &Path,
        root: &Path,
        address: SocketAddr,
        token_env: String,
    ) -> FResult<Self> {
        let store = store.canonicalize()?;
        let dir_lock = fs::File::open(&store)?;
        dir_lock.lock()?;
        let path = store.join(FILE);
        // An old advertisement may survive an unclean shutdown. Only replace a valid
        // record in this store after the new server has acquired exclusive ownership.
        // A record that names another store location came with a copy of the store
        // (a restore while its owner ran): no owner of this store wrote it, so this
        // one replaces it. Every other refusal stands.
        match fs::symlink_metadata(&path) {
            Ok(_) => match Record::load(&store) {
                Ok(_) => {}
                Err(FoundryError::InvalidArgument(message)) if message == FOREIGN => {}
                Err(e) => return Err(e),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        let record = Record {
            v: 1,
            instance: uuid::Uuid::new_v4(),
            pid: std::process::id(),
            root: root.canonicalize()?,
            location: crate::digest(store.as_os_str().as_encoded_bytes()),
            endpoint: Config {
                url: format!("http://{address}/mcp"),
                token_env,
            },
        };
        record.endpoint.validate()?;
        let tmp = store.join(format!(".foundry-owner-{}.tmp", record.instance));
        let mut opts = fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut file = opts.open(&tmp)?;
        let result = (|| -> FResult<()> {
            file.write_all(&serde_json::to_vec(&record)?)?;
            file.sync_all()?;
            fs::rename(&tmp, &path)?;
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        result?;
        Ok(Self {
            path,
            instance: record.instance,
        })
    }
}
impl Drop for Advertisement {
    fn drop(&mut self) {
        let Some(dir_lock) = self.path.parent().and_then(|p| fs::File::open(p).ok()) else {
            return;
        };
        if dir_lock.lock().is_err() {
            return;
        }
        if self
            .path
            .parent()
            .and_then(|p| Record::load(p).ok())
            .is_some_and(|r| r.instance == self.instance)
        {
            let _ = fs::remove_file(&self.path);
        }
    }
}

struct Bridge {
    owner: rmcp::service::Peer<RoleClient>,
    info: rmcp::model::ServerConfig,
}
impl rmcp::ServerHandler for Bridge {
    fn get_info(&self) -> rmcp::model::ServerConfig {
        self.info.clone()
    }
    async fn list_tools(
        &self,
        req: Option<rmcp::model::PaginatedRequestParams>,
        _: rmcp::service::RequestContext<rmcp::RoleServer>,
    ) -> Result<rmcp::model::ListToolsResult, rmcp::ErrorData> {
        self.owner
            .list_tools(req)
            .await
            .map_err(|_| rmcp::ErrorData::internal_error("owner catalog unavailable", None))
    }
    async fn call_tool(
        &self,
        req: CallToolRequestParams,
        ctx: rmcp::service::RequestContext<rmcp::RoleServer>,
    ) -> Result<rmcp::model::CallToolResponse, rmcp::ErrorData> {
        tokio::select! {
            _=ctx.ct.cancelled()=>Err(rmcp::ErrorData::internal_error("client cancelled",None)),
            reply=self.owner.call_tool(req)=>reply.map(Into::into).map_err(|_|rmcp::ErrorData::internal_error("owner tool unavailable",None))
        }
    }
}
async fn verify_store(owner: &RunningService<RoleClient, ()>, record: &Record) -> FResult<()> {
    let status: Value = serde_json::from_str(&call(owner, "status", json!({})).await?)?;
    if status["store_location_id"] != record.location {
        return Err(invalid("owner serves another store"));
    }
    Ok(())
}
pub(crate) fn serve_stdio(store: &Path, port: u16, env: &str, coding_agent: bool) -> FResult<()> {
    use rmcp::ServiceExt;
    let record = Record::load(store)?;
    if record.endpoint.url != format!("http://127.0.0.1:{port}/mcp")
        || record.endpoint.token_env != env
    {
        return Err(invalid(
            "configured endpoint differs from owner advertisement",
        ));
    }
    let (token, http) = record
        .endpoint
        .credentials()
        .map_err(|_| invalid("owner credential unavailable"))?;
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(async {
            // Stdio hosts may close the pipe or terminate their child. Keep the
            // upstream service until its authenticated DELETE has completed.
            #[cfg(unix)]
            let mut term =
                tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
            let shutdown = async {
                #[cfg(unix)]
                tokio::select! { _=term.recv()=>{},_=tokio::signal::ctrl_c()=>{} }
                #[cfg(not(unix))]
                let _ = tokio::signal::ctrl_c().await;
            };
            let open = |endpoint: Config| {
                let (token, http) = (&token, &http);
                async move {
                    tokio::time::timeout(Duration::from_secs(8), endpoint.connect(token, http))
                        .await
                        .map_err(|_| invalid("owner connection timed out"))?
                        .map_err(|_| invalid("advertised owner is unavailable"))
                }
            };
            let mut owner = open(record.endpoint.clone()).await?;
            if coding_agent {
                // The profile has no `status`, so the store is checked first.
                let checked = verify_store(&owner, &record).await;
                let _ = owner.cancel().await;
                checked?;
                owner = open(Config {
                    url: format!("{}/{}", record.endpoint.url, crate::mcp::CODING_AGENT),
                    ..record.endpoint.clone()
                })
                .await?;
            }
            let serve = async {
                if coding_agent {
                    // An older owner answers this address with its full catalog.
                    let tools = owner
                        .list_tools(None)
                        .await
                        .map_err(|_| invalid("owner catalog unavailable"))?;
                    if !tools.tools.iter().any(|t| t.name == "find_decisions") {
                        return Err(invalid(
                            "the running owner does not serve the coding-agent profile; start it from this version with --experimental-task-context",
                        ));
                    }
                } else {
                    verify_store(&owner, &record).await?;
                }
                let peer = owner
                    .peer_info()
                    .ok_or_else(|| invalid("owner initialization missing"))?;
                let mut info = rmcp::model::ServerConfig::new(
                    rmcp::model::ServerCapabilities::builder()
                        .enable_tools()
                        .build(),
                );
                info.instructions = peer.instructions.clone();
                let service = Bridge {
                    owner: owner.peer().clone(),
                    info,
                }
                .serve(rmcp::transport::stdio())
                .await
                .map_err(|_| invalid("stdio bridge initialization failed"))?;
                service
                    .waiting()
                    .await
                    .map_err(|_| invalid("stdio bridge stopped unexpectedly"))?;
                Ok(())
            };
            let result = tokio::select! {r=serve=>r, _=shutdown=>Ok(())};
            owner
                .cancel()
                .await
                .map_err(|_| invalid("owner session cleanup failed"))?;
            result
        })
}
fn git_common(path: &Path) -> FResult<PathBuf> {
    let result = std::process::Command::new("git")
        .arg("-C")
        .arg(path)
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_COMMON_DIR")
        .output()?;
    if !result.status.success() {
        return Err(invalid("worktree association requires a Git checkout"));
    }
    let text =
        std::str::from_utf8(&result.stdout).map_err(|_| invalid("invalid git common directory"))?;
    Ok(Path::new(text.trim_end_matches(['\r', '\n'])).canonicalize()?)
}

/// The canonical Git common directory and top level of the checkout holding
/// `dir`.
fn checkout(dir: &Path) -> FResult<(PathBuf, PathBuf)> {
    let result = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "rev-parse",
            "--path-format=absolute",
            "--git-common-dir",
            "--show-toplevel",
        ])
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_COMMON_DIR")
        .output()?;
    let text = std::str::from_utf8(&result.stdout)
        .ok()
        .filter(|_| result.status.success());
    let mut lines = text.into_iter().flat_map(str::lines);
    match (lines.next(), lines.next(), lines.next()) {
        (Some(common), Some(top), None) => Ok((
            Path::new(common).canonicalize()?,
            Path::new(top).canonicalize()?,
        )),
        _ => Err(invalid("worktree association requires a Git checkout")),
    }
}

/// For an edit hook in a linked worktree: the directory there that matches the
/// owner's project root, and `file`'s path under it. Refused unless `file` is
/// in a checkout that shares the owner root's Git common directory and is not
/// the owner's own checkout.
pub(crate) fn linked_checkout(store: &Path, file: &Path) -> FResult<(PathBuf, String)> {
    let record = Record::load(store)?;
    let root = record.root.canonicalize()?;
    let (common, primary) = checkout(&root)?;
    let dir = file
        .parent()
        .ok_or_else(|| invalid("edited file has no directory"))?;
    let (file_common, top) = checkout(dir)?;
    if file_common != common || top == primary {
        return Err(invalid(
            "the edited file is not in a linked worktree of the owner's repository",
        ));
    }
    let base = top.join(
        root.strip_prefix(&primary)
            .map_err(|_| invalid("owner root is outside its checkout"))?,
    );
    let relative = file
        .strip_prefix(&base)
        .ok()
        .and_then(Path::to_str)
        .filter(|relative| !relative.is_empty())
        .ok_or_else(|| invalid("edited file is outside the owner's project in this worktree"))?;
    Ok((base, relative.to_owned()))
}

/// Ask the store's running owner about one host event. `None` for an owner
/// that is stopped, older, busy past `wait`, or has nothing to say.
pub(crate) fn ask_hook(
    store: &Path,
    mut request: crate::agent_hook::Request,
    max: usize,
    wait: Duration,
) -> Option<String> {
    let record = Record::load(store).ok()?;
    let (token, http) = record.endpoint.credentials().ok()?;
    request.location.clone_from(&record.location);
    let body = serde_json::to_vec(&request)
        .ok()
        .filter(|body| body.len() <= max)?;
    let url = format!("{}/hook", record.endpoint.url.strip_suffix("/mcp")?);
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()?
        .block_on(async {
            tokio::time::timeout(wait, async {
                let reply = http
                    .post(url)
                    .bearer_auth(token)
                    .header("content-type", "application/json")
                    .body(body)
                    .send()
                    .await
                    .ok()?;
                if reply.status() != reqwest::StatusCode::OK {
                    return None;
                }
                reply.text().await.ok().filter(|text| !text.is_empty())
            })
            .await
            .ok()
            .flatten()
        })
}

async fn call(
    client: &RunningService<RoleClient, ()>,
    tool: &'static str,
    args: Value,
) -> FResult<String> {
    // These requests are verified reads. A competing owner operation can briefly
    // occupy its zero-wait engine slot; retry only that explicit refusal.
    for attempt in 0..=6 {
        let result = client
            .call_tool(
                CallToolRequestParams::new(tool).with_arguments(
                    args.as_object()
                        .ok_or_else(|| invalid("expected tool arguments"))?
                        .clone(),
                ),
            )
            .await
            .map_err(|_| invalid("owner tool call failed"))?;
        let body = result
            .content
            .first()
            .and_then(|c| c.as_text())
            .filter(|_| result.content.len() == 1)
            .ok_or_else(|| invalid("unexpected owner response"))?;
        if result.is_error == Some(true) {
            if attempt < 6
                && serde_json::from_str::<Value>(&body.text)
                    .is_ok_and(|err| err["code"] == "busy" && err["retryable"] == true)
            {
                tokio::time::sleep(Duration::from_millis(10 << attempt)).await;
                continue;
            }
            return Err(invalid(&body.text));
        }
        return Ok(body.text.clone());
    }
    unreachable!()
}
/// Why a read of the advertised owner failed, as `doctor`'s stable live code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Live {
    /// The owner's token variable is unset or invalid here, or the owner
    /// rejected its value.
    Credential,
    /// The connection failed or timed out.
    Unreachable,
    /// The answering owner serves another store.
    OtherStore,
    /// An error result, a deadline or any other failure after connecting.
    Refused,
}

impl Live {
    fn code(self) -> &'static str {
        match self {
            Self::Credential => "credential_unavailable",
            Self::Unreachable => "unreachable",
            Self::OtherStore => "other_store",
            Self::Refused => "refused",
        }
    }

    fn fix(self) -> &'static str {
        match self {
            Self::Credential => {
                "Set the token variable named in the owner's launch to the value the owner was started with, then rerun doctor."
            }
            Self::Unreachable => {
                "Start this store's owner again with its launcher; the published record names a server that does not answer."
            }
            Self::OtherStore => {
                "The published port answers for another store; restart this store's owner."
            }
            Self::Refused => {
                "The owner answered with an error or missed the read deadline; check its log and retry."
            }
        }
    }
}

pub(crate) fn read(
    store: &Path,
    worktree: bool,
    tool: &'static str,
    args: Value,
    doctor: bool,
) -> FResult<String> {
    read_live(store, worktree, tool, args, doctor).map_err(|(_, error)| error)
}

/// [`read`], with each failure classified for `doctor`. The error text is
/// unchanged.
fn read_live(
    store: &Path,
    worktree: bool,
    tool: &'static str,
    args: Value,
    doctor: bool,
) -> Result<String, (Live, FoundryError)> {
    let refused = |error: FoundryError| (Live::Refused, error);
    let record = Record::load(store).map_err(refused)?;
    if worktree
        && git_common(&std::env::current_dir().map_err(|e| refused(e.into()))?).map_err(refused)?
            != git_common(&record.root).map_err(refused)?
    {
        return Err(refused(invalid(
            "worktree and owner have different Git common directories",
        )));
    }
    let (token, http) = record.endpoint.credentials().map_err(|_| {
        (
            Live::Credential,
            invalid("owner credential is missing or invalid"),
        )
    })?;
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| refused(e.into()))?;
    rt.block_on(async {
        let connected = tokio::time::timeout(
            Duration::from_secs(8),
            record.endpoint.connect_terminal(&token, &http),
        )
        .await
                .map_err(|_| (Live::Unreachable, invalid("owner connection timed out")))?;
        let client = match connected {
            Ok(client) => client,
            Err(_) => {
                // For doctor only: one bounded probe tells a rejected token
                // from a server that does not answer. The owner's bearer gate
                // answers 401 before any protocol or session work.
                let rejected = doctor
                    && tokio::time::timeout(
                        Duration::from_secs(2),
                        http.post(&record.endpoint.url).bearer_auth(&token).send(),
                    )
                    .await
                    .ok()
                    .and_then(Result::ok)
                    .is_some_and(|r| r.status() == reqwest::StatusCode::UNAUTHORIZED);
                let live = if rejected {
                    Live::Credential
                } else {
                    Live::Unreachable
                };
                return Err((live, invalid("advertised owner is unavailable")));
            }
        };
        let perform = async {
            let raw = call(&client, "status", json!({})).await.map_err(refused)?;
            let status: Value = serde_json::from_str(&raw).map_err(|e| refused(e.into()))?;
            if status["store_location_id"] != record.location {
                return Err((Live::OtherStore, invalid("connected owner serves another store")));
            }
            if doctor {
                let report = json!({"connection":"authenticated_http","pid":record.pid,"url":record.endpoint.url,"root":record.root,"status":status});
                return serde_json::to_string_pretty(&report).map_err(|e| refused(e.into()));
            }
            if tool == "status" {
                return Ok(raw);
            }
            call(&client, tool, args).await.map_err(refused)
        };
        let result = tokio::time::timeout(Duration::from_secs(15), perform).await;
        client
            .cancel()
            .await
            .map_err(|_| refused(invalid("owner session cleanup failed")))?;
        result.map_err(|_| refused(invalid("owner read deadline exceeded")))?
    })
}

/// One `doctor` layer: a stable code, whether it blocks a client, and a
/// one-line fix.
fn layer(code: &str, blocking: bool, fix: &str) -> Value {
    json!({"code": code, "blocking": blocking, "fix": fix})
}

/// The published owner's port and token variable, when a valid record exists.
fn published(store: &Path) -> Option<(u16, String)> {
    let record = Record::load(store).ok()?;
    let port = reqwest::Url::parse(&record.endpoint.url).ok()?.port()?;
    Some((port, record.endpoint.token_env))
}

/// `doctor`: the existing `connection` report plus `layers`, with
/// `registration` read from a named host file when one is given.
pub(crate) fn doctor(
    store: &Path,
    host: Option<(&str, &Path)>,
) -> crate::adapter_error::AResult<Value> {
    let registration = match host {
        None => layer(
            "not_checked",
            false,
            "Name the host file with --host HOST --host-config FILE to check Foundry's entry.",
        ),
        Some((host, file)) => {
            let owner = published(store);
            let owner = owner.as_ref().map(|(port, env)| (*port, env.as_str()));
            let found = crate::bootstrap::registration(host, file, store, owner)?;
            layer(found.code(), found.blocking(), found.fix())
        }
    };
    let mut report = doctor_connection(store)?;
    report["layers"]["registration"] = registration;
    Ok(report)
}

/// The `connection` report and the owner and live layers.
fn doctor_connection(store: &Path) -> FResult<Value> {
    if store.join(FILE).try_exists()? {
        // A record that does not load names no owner; no connection is tried.
        if let Err(e) = Record::load(store) {
            return Ok(json!({
                "connection": "advertised_unavailable",
                "reason": e.to_string(),
                "layers": {
                    "owner": layer("record_invalid", true, "The published owner record is not a valid private record for this store location; stop any server for this store, remove its .foundry-owner-v1.json and start the owner again."),
                    "live": layer("not_attempted", false, "No valid owner record, so no connection was attempted."),
                },
            }));
        }
        let owner = layer(
            "advertised",
            false,
            "None needed: a published record names this store's owner.",
        );
        return Ok(match read_live(store, false, "status", json!({}), true) {
            Ok(v) => {
                let mut report: Value = serde_json::from_str(&v)?;
                report["layers"] =
                    json!({"owner": owner, "live": layer("connected", false, "None needed.")});
                report
            }
            Err((live, e)) => json!({
                "connection": "advertised_unavailable",
                "reason": e.to_string(),
                "layers": {"owner": owner, "live": layer(live.code(), true, live.fix())},
            }),
        });
    }
    let not_attempted = layer(
        "not_attempted",
        false,
        "No published owner record, so no connection was attempted.",
    );
    match Engine::open_existing(store) {
        Ok(engine) => Ok(
            json!({"connection":"offline","root":engine.workspace_root(),"status":engine.status()?,"semantic_worker":"no resident owner","layers":{"owner":layer("offline",false,"None needed: commands open the store directly. Start a shared owner for host access."),"live":not_attempted}}),
        ),
        Err(FoundryError::StoreBusy) => {
            let holders = std::process::Command::new("lsof")
                .args(["-F", "p", "--"])
                .arg(store.join("knowledge.redb"))
                .output()
                .ok()
                .map(|o| {
                    String::from_utf8_lossy(&o.stdout)
                        .lines()
                        .filter_map(|s| s.strip_prefix('p')?.parse::<u32>().ok())
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            Ok(
                json!({"connection":"busy_unadvertised","database_holder_pids":holders,"layers":{"owner":layer("busy_unadvertised",true,"A server without a published record holds the store; stop it, or restart it with --transport streamable-http --advertise-owner."),"live":not_attempted}}),
            )
        }
        Err(e) => Err(e),
    }
}
