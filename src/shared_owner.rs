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
fn invalid(s: &str) -> FoundryError {
    FoundryError::InvalidArgument(s.into())
}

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
    fn load(store: &Path) -> FResult<Self> {
        let store = store.canonicalize()?;
        let path = store.join(FILE);
        let mut opts = fs::OpenOptions::new();
        opts.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
        }
        let file = opts.open(&path)?;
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
        if row.v != 1 || row.location != crate::digest(store.as_os_str().as_encoded_bytes()) {
            return Err(invalid("owner metadata belongs to another store location"));
        }
        row.endpoint.validate()?;
        Ok(row)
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
        match fs::symlink_metadata(&path) {
            Ok(_) => {
                Record::load(&store)?;
            }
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
pub(crate) fn serve_stdio(store: &Path, port: u16, env: &str) -> FResult<()> {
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
            let owner = tokio::time::timeout(
                Duration::from_secs(8),
                record.endpoint.connect(&token, &http),
            )
            .await
            .map_err(|_| invalid("owner connection timed out"))?
            .map_err(|_| invalid("advertised owner is unavailable"))?;
            let serve = async {
                let status: Value =
                    serde_json::from_str(&call(&owner, "status", json!({})).await?)?;
                if status["store_location_id"] != record.location {
                    return Err(invalid("owner serves another store"));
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
pub(crate) fn read(
    store: &Path,
    worktree: bool,
    tool: &'static str,
    args: Value,
    doctor: bool,
) -> FResult<String> {
    let record = Record::load(store)?;
    if worktree && git_common(&std::env::current_dir()?)? != git_common(&record.root)? {
        return Err(invalid(
            "worktree and owner have different Git common directories",
        ));
    }
    let (token, http) = record
        .endpoint
        .credentials()
        .map_err(|_| invalid("owner credential is missing or invalid"))?;
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    rt.block_on(async {
        let client=tokio::time::timeout(Duration::from_secs(8),record.endpoint.connect(&token,&http))
            .await.map_err(|_|invalid("owner connection timed out"))?.map_err(|_|invalid("advertised owner is unavailable"))?;
        let perform=async {
            let raw=call(&client,"status",json!({})).await?;
            let status:Value=serde_json::from_str(&raw)?;
            if status["store_location_id"]!=record.location {return Err(invalid("connected owner serves another store"))}
            if doctor {
                let report=json!({"connection":"authenticated_http","pid":record.pid,"url":record.endpoint.url,"root":record.root,"status":status});
                return Ok(serde_json::to_string_pretty(&report)?);
            }
            if tool=="status"{return Ok(raw)}
            call(&client,tool,args).await
        };
        let result=tokio::time::timeout(Duration::from_secs(15),perform).await;
        client.cancel().await.map_err(|_|invalid("owner session cleanup failed"))?;
        result.map_err(|_|invalid("owner read deadline exceeded"))?
    })
}
pub(crate) fn doctor(store: &Path) -> FResult<Value> {
    if store.join(FILE).try_exists()? {
        return Ok(match read(store, false, "status", json!({}), true) {
            Ok(v) => serde_json::from_str(&v)?,
            Err(e) => json!({"connection":"advertised_unavailable","reason":e.to_string()}),
        });
    }
    match Engine::open_existing(store) {
        Ok(engine) => Ok(
            json!({"connection":"offline","root":engine.workspace_root(),"status":engine.status()?,"semantic_worker":"no resident owner"}),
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
            Ok(json!({"connection":"busy_unadvertised","database_holder_pids":holders}))
        }
        Err(e) => Err(e),
    }
}
