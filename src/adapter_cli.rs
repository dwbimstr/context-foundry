//! The 003 adapter commands (`mcp`, `bootstrap`, `connect`, `usage`,
//! `gateway`, `gateway-omp`). The core CLI flattens [`AdapterCommand`] into
//! its one `clap` parser and hands the parsed command to [`run`]; nothing
//! here opens a store except `mcp` and `bootstrap --apply`, through the
//! library modules. The gateway commands never open a store.
use crate::{FResult, FoundryError, adapter_error::AResult};
use clap::Subcommand;
use std::{io::Read, path::PathBuf};

#[derive(Subcommand)]
pub enum AdapterCommand {
    /// Serve the seven MCP tools
    /// (search/context/retrieve/index/status/memory/references): stdio by
    /// default, or one shared owner at /mcp with --transport
    /// streamable-http.
    #[command(group(
        clap::ArgGroup::new("isolated_workers")
            .multiple(true)
            .args(["semantic_profile", "decision_semantic_profile", "policy_config"])
    ))]
    Mcp {
        /// Write bounded retrieval diagnostics in a NEW private run directory.
        #[arg(long, value_name = "DIR")]
        retrieval_trace_dir: Option<PathBuf>,
        /// Select behavioral evidence for lexical context; disable with =false.
        #[arg(long, action = clap::ArgAction::Set, num_args = 0..=1,
              require_equals = true, default_missing_value = "true",
              default_value_t = crate::store::DEFAULT_BEHAVIOR_CONTEXT)]
        experimental_behavior_context: bool,
        /// Enable explicit experimental task state and reversible views.
        #[arg(long)]
        experimental_task_context: bool,
        /// Serve three short tools for a coding agent instead of the desktop
        /// catalog; turns notebooks on. A shared HTTP owner with notebooks
        /// serves both, this one at /mcp/coding-agent.
        #[arg(long, value_name = "PROFILE", value_parser = [crate::mcp::CODING_AGENT])]
        profile: Option<String>,
        /// Rank a small set of saved decisions locally after a title-blind lookup misses.
        #[arg(long, value_name = "FILE", requires = "experimental_task_context")]
        decision_semantic_profile: Option<PathBuf>,
        /// Admit a verified restored copy for explicit desktop session switching (shared HTTP only).
        #[arg(long, value_name = "MANIFEST", requires = "experimental_task_context")]
        desktop_restore: Option<PathBuf>,
        /// Publish owner-only connection metadata for explicit local CLI readers.
        #[arg(long)]
        advertise_owner: bool,
        /// Watch the admitted primary repository for source changes.
        #[arg(long)]
        watch: bool,
        /// Repository root; canonicalized and bound once.
        #[arg(long)]
        root: PathBuf,
        /// `stdio` (default) or `streamable-http`.
        #[arg(long, default_value = "stdio")]
        transport: String,
        /// IPv4 loopback bind for streamable-http, e.g. 127.0.0.1:9633 (port 0 = free port).
        #[arg(long)]
        bind: Option<String>,
        /// Environment variable NAME carrying the HTTP bearer secret (never the secret itself).
        #[arg(long = "auth-token-env")]
        auth_token_env: Option<String>,
        /// Budget policy file: {"foundry_budget": {"v":1, ...}} (config v1).
        #[arg(long)]
        budget: Option<PathBuf>,
        /// Admit an outside repository as `ROOT=STORE` (repeat for up to 8
        /// references); validated and opened once before serving.
        #[arg(long = "reference", value_name = "ROOT=STORE")]
        reference: Vec<String>,
        /// Omit the `memory` tool and refuse `include_memory`; records are
        /// never touched by disabling.
        #[arg(long = "no-memory")]
        no_memory: bool,
        /// Serve project memory and notebooks read-only: reads answer and
        /// every memory or notebook write is refused; nothing stored is
        /// touched. Source indexing is unaffected.
        #[arg(long = "memory-read-only", conflicts_with = "no_memory")]
        memory_read_only: bool,
        /// 009 T002: serve semantic evidence from this profile. ONE resident
        /// worker starts before serving; a refused or failed start leaves
        /// baseline results with the reason named in every response header.
        #[arg(long = "semantic-profile", value_name = "FILE")]
        semantic_profile: Option<PathBuf>,
        /// 013 T003: serve the learned routing policy this config v2 file
        /// selects (`foundry learning select`). Validated and loaded ONCE
        /// before serving; an invalid config or a failed start leaves
        /// deterministic routing with the reason in the header and status.
        /// Rollback: restart with the prior config file, or without one.
        #[arg(long = "policy-config", value_name = "FILE")]
        policy_config: Option<PathBuf>,
        /// Required to run the development-isolated workers (normal
        /// admission stays closed until platform isolation acceptance).
        #[arg(long = "development-isolation", requires = "isolated_workers")]
        development_isolation: bool,
        /// 009: bytes of vector cache this owner's preparation may hold
        /// (default 2 GiB); at the cap preparation stops `cache_full`.
        #[arg(
            long = "semantic-cache-cap",
            value_name = "BYTES",
            requires = "semantic_profile",
            value_parser = clap::value_parser!(u64).range(1..)
        )]
        semantic_cache_cap: Option<u64>,
        /// Continuously prepare accepted source changes; pair with --watch for filesystem edits.
        #[arg(long, requires = "semantic_profile")]
        semantic_maintain: bool,
        /// Admit selective source/area generation through this explicit HTTP profile.
        #[arg(long, value_name = "FILE")]
        knowledge_profile: Option<PathBuf>,
        /// Maintain generated knowledge for accepted changes (pair with --watch).
        #[arg(long, requires = "knowledge_profile")]
        knowledge_maintain: bool,
        /// Opt-in owner-wide worker memory ceilings and background headroom policy.
        #[arg(long, value_name = "FILE")]
        model_resources: Option<PathBuf>,
    },
    /// Inspect bootstrap; `--apply` indexes source and optionally prepares semantics within explicit limits.
    Bootstrap {
        #[arg(long)]
        root: PathBuf,
        #[arg(long)]
        apply: bool,
        #[arg(long, value_delimiter = ',', default_value = "lexical")]
        components: Vec<String>,
        #[arg(long = "graph-index")]
        graph_index: Option<PathBuf>,
        #[arg(long = "graph-snapshot")]
        graph_snapshot: Option<PathBuf>,
        #[arg(long)]
        profile: Option<PathBuf>,
        /// Semantic preparation seconds after source/graph indexing; omitted starts no model work.
        #[arg(long, requires_all = ["apply", "profile"], value_parser = clap::value_parser!(u64).range(1..))]
        semantic_budget_seconds: Option<u64>,
        /// Explicitly admit the development worker isolation profile.
        #[arg(long, requires = "semantic_budget_seconds")]
        development_isolation: bool,
        /// Vector-cache ceiling for semantic preparation (default 2 GiB).
        #[arg(long, requires = "semantic_budget_seconds", value_name = "BYTES", value_parser = clap::value_parser!(u64).range(1..))]
        semantic_cache_cap: Option<u64>,
    },
    /// Print per-project host MCP configuration; never edits host files unless
    /// `--apply-config FILE` authorizes the positively owned block, or
    /// `--remove-config FILE` removes it again.
    #[command(group(clap::ArgGroup::new("connect_embedding").multiple(true).args(["semantic_profile","decision_semantic_profile"])))]
    Connect {
        /// Target host for the generated project registration.
        #[arg(long, required_unless_present = "remove_config")]
        host: Option<String>,
        #[arg(long, required_unless_present = "remove_config")]
        root: Option<PathBuf>,
        #[arg(long = "print-config")]
        print_config: bool,
        /// Authorize inserting the owned block into this host config file.
        #[arg(long = "apply-config")]
        apply_config: Option<PathBuf>,
        /// Remove exactly the positively owned block from this host config
        /// file, restoring the bytes it had before `--apply-config`.
        #[arg(
            long = "remove-config",
            value_name = "FILE",
            conflicts_with_all = [
                "host", "root", "print_config", "apply_config", "http_port",
                "token_env", "budget", "reference", "experimental_task_context", "resume_task",
                "semantic_profile", "knowledge_profile", "development_isolation", "profile",
            ]
        )]
        remove_config: Option<PathBuf>,
        /// Print shared-HTTP configuration for this IPv4 loopback port.
        #[arg(long = "http-port", visible_alias = "shared-http")]
        http_port: Option<u16>,
        /// Environment variable NAME the host reads the bearer token from.
        #[arg(long = "token-env")]
        token_env: Option<String>,
        /// Budget policy file: {"foundry_budget": {"v":1, ...}} (config v1).
        #[arg(long)]
        budget: Option<PathBuf>,
        /// Admit an outside repository as `ROOT=STORE` on the launched owner
        /// (repeat for up to 8 references); recorded in the printed argv.
        #[arg(long = "reference", value_name = "ROOT=STORE")]
        reference: Vec<String>,
        /// Include the opt-in task_context tool on the launched owner.
        #[arg(long)]
        experimental_task_context: bool,
        /// Register the coding-agent profile and print its hook (Claude Code
        /// only); turns notebooks on.
        #[arg(long, value_name = "PROFILE", value_parser = [crate::mcp::CODING_AGENT])]
        profile: Option<String>,
        /// Also print a Claude Code session-start hook that re-delivers this
        /// notebook's view after a compaction or resume. Never written to
        /// host settings.
        #[arg(long = "resume-task", value_name = "TASK_ID")]
        resume_task: Option<String>,
        /// Forward this semantic serving profile; printing does not load it.
        #[arg(long, value_name = "FILE")]
        semantic_profile: Option<PathBuf>,
        /// Forward the decision recovery profile to an experimental notebook owner.
        #[arg(long, value_name = "FILE", requires = "experimental_task_context")]
        decision_semantic_profile: Option<PathBuf>,
        /// Forward this knowledge profile without enabling generation maintenance.
        #[arg(long, value_name = "FILE")]
        knowledge_profile: Option<PathBuf>,
        /// Explicitly admit the selected embedding worker at launch.
        #[arg(long, requires = "connect_embedding")]
        development_isolation: bool,
    },
    /// Foreground owned-model gateway (003 T004): a loopback-only SSE
    /// forwarder for the pinned OMP 18.6.0 / glm-5.3-flash profile, with
    /// usage receipts; never opens the source store.
    Gateway {
        /// Strict gateway config v1 JSON file (names and paths, never secrets).
        #[arg(long)]
        config: PathBuf,
    },
    /// Run OMP through the gateway in a fresh, dedicated, non-default profile.
    GatewayOmp {
        /// Gateway config v1 JSON file (same file as `foundry gateway`).
        #[arg(long)]
        config: PathBuf,
        /// Single-line upstream key file; omitted uses the config's credential_env.
        #[arg(long = "key-file")]
        key_file: Option<PathBuf>,
        /// Fresh profile name; an existing profile is refused, never overwritten.
        #[arg(long)]
        profile: String,
        /// low|high|max. Explicit so OMP never runs `auto` judge side requests.
        #[arg(long, default_value = "max", value_parser = ["low", "high", "max"])]
        thinking: String,
        /// Use ordinary paginated body reads instead of OMP's automatic code summaries.
        #[arg(long)]
        body_reads: bool,
        /// OMP executable; defaults to `omp` on PATH.
        #[arg(long)]
        omp: Option<PathBuf>,
        /// Extra arguments passed to OMP after `--`.
        #[arg(last = true)]
        omp_args: Vec<String>,
    },
    /// Offline usage-receipt tools; open no store and no provider connection.
    Usage {
        #[command(subcommand)]
        action: UsageAction,
    },
}

#[derive(Subcommand)]
pub enum UsageAction {
    /// Account for declared task attempts and shared preparation/maintenance costs.
    Economics {
        /// Bounded manifest of receipt logs and externally reported task outcomes.
        #[arg(long)]
        manifest: PathBuf,
    },
    /// Summarize known totals plus missing/conflicting coverage (<=16 MiB, <=10,000 rows).
    Summarize {
        #[arg(long)]
        input: PathBuf,
    },
    /// Import one host session record (offline counters only; no store).
    Import {
        /// Host session format: `omp`, `codex` or `claude-code`.
        #[arg(long)]
        host: crate::usage::UsageHost,
        /// The host's own session JSONL file.
        #[arg(long)]
        session: PathBuf,
        /// Claude Code only: rules whose exact text is looked for in the main
        /// chat, `{"v":1,"rules":[{"id","text"}]}`. Prints verdicts, never text.
        #[arg(long)]
        rules: Option<PathBuf>,
    },
}

fn read_budget(path: Option<&std::path::Path>) -> FResult<crate::config::BudgetConfig> {
    let Some(path) = path else {
        return Ok(crate::config::BudgetConfig::default());
    };
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(crate::config::CONFIG_MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    crate::config::BudgetConfig::parse(&bytes)
}

/// Strict IPv4 loopback authority: `127.0.0.1:PORT`. Anything else
/// (localhost, IPv6, wildcard, LAN) is invalid; there is no public listener.
fn parse_loopback_bind(raw: &str) -> FResult<u16> {
    let invalid = || {
        FoundryError::InvalidArgument(
            "--bind must be an explicit IPv4 loopback address 127.0.0.1:PORT".into(),
        )
    };
    let (host, port) = raw.rsplit_once(':').ok_or_else(invalid)?;
    if host != "127.0.0.1" {
        return Err(invalid());
    }
    port.parse::<u16>().map_err(|_| invalid())
}

fn serve_mcp(
    options: crate::mcp::ServerOptions,
    profile: crate::mcp::Profile,
    transport: &str,
    bind: Option<String>,
    auth_token_env: Option<String>,
    desktop_restore: Option<PathBuf>,
    advertise_owner: bool,
) -> AResult<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| FoundryError::Internal(e.into()))?;
    match transport {
        "stdio" => {
            if advertise_owner {
                return Err(FoundryError::InvalidArgument(
                    "--advertise-owner requires streamable-http".into(),
                )
                .into());
            }
            if desktop_restore.is_some() {
                return Err(FoundryError::InvalidArgument(
                    "--desktop-restore requires shared HTTP".into(),
                )
                .into());
            }
            if bind.is_some() || auth_token_env.is_some() {
                return Err(FoundryError::InvalidArgument(
                    "--bind and --auth-token-env apply only to --transport streamable-http".into(),
                )
                .into());
            }
            runtime.block_on(crate::mcp::serve_stdio_profile(options, profile))
        }
        "streamable-http" => {
            let bind = bind.ok_or_else(|| {
                FoundryError::InvalidArgument("--bind is required for streamable-http".into())
            })?;
            let token_env = auth_token_env.ok_or_else(|| {
                FoundryError::InvalidArgument(
                    "--auth-token-env is required for streamable-http".into(),
                )
            })?;
            let port = parse_loopback_bind(&bind)?;
            runtime.block_on(async move {
                let shutdown = tokio_util::sync::CancellationToken::new();
                let store_path = options.store.clone();
                let root_path = options.root.clone();
                let env_name = token_env.clone();
                let serve = crate::mcp::serve_desktop_http(
                    options,
                    crate::mcp::HttpOptions {
                        port,
                        token_env,
                        keep_alive: crate::mcp::SESSION_KEEP_ALIVE,
                        shutdown: shutdown.clone(),
                    },
                    desktop_restore.as_deref(),
                )
                .await?;
                let _advertised = if advertise_owner {
                    Some(crate::shared_owner::Advertisement::publish(
                        &store_path,
                        &root_path,
                        serve.address,
                        env_name,
                    )?)
                } else {
                    None
                };
                // One machine-readable line so a launcher can learn a port-0 bind.
                println!(
                    "{}",
                    serde_json::json!({"listening": format!("http://{}/mcp", serve.address)})
                );
                let mut done = serve.done;
                let stop = shutdown.clone();
                tokio::spawn(async move {
                    #[cfg(unix)]
                    {
                        let mut term = tokio::signal::unix::signal(
                            tokio::signal::unix::SignalKind::terminate(),
                        )
                        .ok();
                        tokio::select! {
                            _ = tokio::signal::ctrl_c() => {},
                            _ = async {
                                match term.as_mut() {
                                    Some(term) => { term.recv().await; }
                                    None => std::future::pending::<()>().await,
                                }
                            } => {},
                        }
                    }
                    #[cfg(not(unix))]
                    {
                        let _ = tokio::signal::ctrl_c().await;
                    }
                    stop.cancel();
                });
                let _ = done.changed().await;
                Ok(())
            })
        }
        other => Err(FoundryError::UnsupportedMode(format!(
            "unsupported transport {other:?}; expected stdio or streamable-http"
        ))
        .into()),
    }
}

/// `store` is the global `--store`; `store_explicit` is whether the operator
/// actually supplied it (bootstrap/connect otherwise default the store to
/// `<canonical-root>/.context-foundry`).
pub fn run(command: AdapterCommand, store: PathBuf, store_explicit: bool) -> AResult<()> {
    match command {
        AdapterCommand::Mcp {
            desktop_restore,
            advertise_owner,
            retrieval_trace_dir,
            experimental_behavior_context,
            experimental_task_context,
            profile,
            decision_semantic_profile,
            watch,
            root,
            transport,
            bind,
            auth_token_env,
            budget,
            reference,
            no_memory,
            memory_read_only,
            semantic_profile,
            policy_config,
            development_isolation,
            semantic_cache_cap,
            semantic_maintain,
            knowledge_profile,
            knowledge_maintain,
            model_resources,
        } => {
            let budget = read_budget(budget.as_deref())?;
            // The value parser admits this one name.
            let profile = match profile {
                Some(_) => crate::mcp::Profile::CodingAgent,
                None => crate::mcp::Profile::Desktop,
            };
            let mut references = Vec::with_capacity(reference.len());
            for raw in &reference {
                references.push(crate::roots::parse_reference(raw)?);
            }
            let decision_fallback = decision_semantic_profile.is_some();
            let share_with_code = semantic_profile.is_some() && decision_fallback;
            crate::bootstrap::validate_embedding_profiles(
                semantic_profile.as_deref(),
                decision_semantic_profile.as_deref(),
            )?;
            let options = crate::mcp::ServerOptions {
                store,
                root,
                references,
                budget,
                no_memory,
                memory_read_only,
                semantic: semantic_profile
                    .or(decision_semantic_profile)
                    .map(|profile| crate::mcp::SemanticServing {
                        cache_cap_bytes: semantic_cache_cap,
                        maintain: semantic_maintain,
                        decision_fallback,
                        share_with_code,
                        ..crate::mcp::SemanticServing::new(profile, development_isolation)
                    }),
                knowledge: knowledge_profile.map(|profile| {
                    crate::knowledge::maintenance::Serving {
                        profile,
                        maintain: knowledge_maintain,
                    }
                }),
                model_resources: model_resources
                    .as_deref()
                    .map(crate::model_resources::Config::load)
                    .transpose()?,
                policy: policy_config
                    .map(|config| crate::policy::PolicyServing::new(config, development_isolation)),
                retrieval_trace_dir,
                experimental_behavior_context,
                experimental_task_context: experimental_task_context
                    || profile == crate::mcp::Profile::CodingAgent,
                watch,
            };
            serve_mcp(
                options,
                profile,
                &transport,
                bind,
                auth_token_env,
                desktop_restore,
                advertise_owner,
            )?
        }
        AdapterCommand::Bootstrap {
            root,
            apply,
            components,
            graph_index,
            graph_snapshot,
            profile,
            semantic_budget_seconds,
            development_isolation,
            semantic_cache_cap,
        } => {
            let store = store_explicit.then_some(store.as_path());
            // Install a signal handler only when the operation receives its
            // cancellation flag; ordinary bootstrap retains default SIGINT.
            let control = if semantic_budget_seconds.is_some() {
                crate::cli::live_control()
            } else {
                crate::Control::unbounded()
            };
            let semantic =
                semantic_budget_seconds.map(|budget_seconds| crate::bootstrap::SemanticRun {
                    budget_seconds,
                    development_isolation,
                    cache_cap_bytes: semantic_cache_cap
                        .unwrap_or(crate::neural::cache::DEFAULT_CACHE_CAP_BYTES),
                    control: &control,
                });
            let report = if apply {
                crate::bootstrap::apply(
                    &root,
                    store,
                    &components,
                    graph_index.as_deref(),
                    graph_snapshot.as_deref(),
                    profile.as_deref(),
                    semantic.as_ref(),
                )?
            } else {
                crate::bootstrap::inspect(
                    &root,
                    store,
                    &components,
                    graph_index.as_deref(),
                    graph_snapshot.as_deref(),
                    profile.as_deref(),
                    &std::env::current_exe()?,
                )?
            };
            println!("{}", serde_json::to_string_pretty(&report)?);
            control.check()?;
            // Exit 1 on incomplete application; inspection can exit 0 with setup requirements.
            if apply && !report.complete {
                return Err(FoundryError::Internal(anyhow::anyhow!(
                    "bootstrap application incomplete; see the report above"
                ))
                .into());
            }
        }
        AdapterCommand::Connect {
            host,
            root,
            print_config,
            apply_config,
            remove_config,
            http_port,
            token_env,
            budget,
            reference,
            experimental_task_context,
            profile,
            resume_task,
            semantic_profile,
            decision_semantic_profile,
            knowledge_profile,
            development_isolation,
        } => {
            if let Some(file) = remove_config {
                let removed = crate::bootstrap::remove_owned_block(&file)?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "config": std::path::absolute(&file)?.display().to_string(),
                        "removed": removed,
                    }))?
                );
                return Ok(());
            }
            let (Some(host), Some(root)) = (host, root) else {
                return Err(FoundryError::InvalidArgument(
                    "connect requires --host and --root".into(),
                )
                .into());
            };
            if !print_config && apply_config.is_none() {
                return Err(FoundryError::InvalidArgument(
                    "connect requires --print-config, --apply-config FILE or --remove-config FILE"
                        .into(),
                )
                .into());
            }
            // The printed argv carries the references exactly as given; only
            // the ROOT=STORE shape is checked here. Admission (duplicates,
            // nesting, `ws16` collisions, count) is the launched owner's.
            for raw in &reference {
                crate::roots::parse_reference(raw)?;
            }
            let canonical_root = root.canonicalize()?;
            let store = if store_explicit {
                std::path::absolute(&store)?
            } else {
                canonical_root.join(".context-foundry")
            };
            let budget_file = budget.as_deref().map(std::path::absolute).transpose()?;
            let printed = crate::bootstrap::connect(&crate::bootstrap::ConnectInfo {
                host,
                binary: std::env::current_exe()?,
                root: canonical_root,
                store,
                budget: read_budget(budget.as_deref())?,
                budget_file,
                experimental_task_context,
                coding_agent: profile.is_some(),
                semantic_profile,
                decision_semantic_profile,
                knowledge_profile,
                development_isolation,
                http_port,
                token_env,
                resume_task,
                references: reference,
            })?;
            if let Some(file) = apply_config {
                crate::bootstrap::apply_owned_block(
                    &file,
                    &printed.owned_block,
                    printed.json_native,
                )?;
            }
            let mut shown = serde_json::json!({
                "host": printed.host,
                "config": printed.config_text,
                "launch": printed.launch,
                "instructions": printed.instructions,
                "capability": printed.capability_note,
                "json_native": printed.json_native,
            });
            if let Some(hook) = printed.session_hook {
                shown["session_hook"] = serde_json::json!(hook);
            }
            if let Some(hook) = printed.edit_hook {
                shown["edit_hook"] = serde_json::json!(hook);
            }
            if let Some(hook) = printed.agent_hook {
                shown["agent_hook"] = serde_json::json!(hook);
            }
            println!("{}", serde_json::to_string_pretty(&shown)?);
        }
        AdapterCommand::Gateway { config } => {
            #[cfg(unix)]
            crate::gateway::run(&config)?;
            #[cfg(not(unix))]
            {
                let _ = config;
                return Err(FoundryError::PlatformUnsupported(
                    "the model gateway needs a unix host".into(),
                )
                .into());
            }
        }
        AdapterCommand::GatewayOmp {
            config,
            key_file,
            profile,
            thinking,
            body_reads,
            omp,
            omp_args,
        } => {
            #[cfg(unix)]
            {
                // OMP's own exit status is the launcher's; cleanup already ran.
                let code = crate::gateway_launch::run(&crate::gateway_launch::Options {
                    config,
                    key_file,
                    profile,
                    thinking,
                    body_reads,
                    omp: omp.unwrap_or_else(|| PathBuf::from("omp")),
                    omp_args,
                })?;
                if code != 0 {
                    std::process::exit(code);
                }
            }
            #[cfg(not(unix))]
            {
                let _ = (
                    config, key_file, profile, thinking, body_reads, omp, omp_args,
                );
                return Err(FoundryError::PlatformUnsupported(
                    "the model gateway needs a unix host".into(),
                )
                .into());
            }
        }
        AdapterCommand::Usage { action } => match action {
            UsageAction::Economics { manifest } => println!(
                "{}",
                serde_json::to_string_pretty(&crate::usage::economics::report(&manifest)?)?
            ),
            UsageAction::Summarize { input } => println!(
                "{}",
                serde_json::to_string_pretty(&crate::receipts::summarize(&input)?)?
            ),
            UsageAction::Import {
                host,
                session,
                rules,
            } => {
                let summary =
                    crate::usage::import_session_with_rules(host, &session, rules.as_deref())?;
                println!("{}", summary.to_json());
            }
        },
    }
    Ok(())
}
