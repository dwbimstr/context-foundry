//! One operator-admitted recovery copy on a shared desktop endpoint. The SDK
//! creates a service per session. Changing the selection only affects that factory.
use super::*;
use serde::Deserialize;
use serde_json::json;
use std::io::Read;
use std::path::Path;
use std::sync::atomic::AtomicBool;

#[derive(Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    store: PathBuf,
    workspace_id: String,
    store_location_id: String,
    task_id: String,
    task_revision: u64,
    entry_id: String,
    author: String,
    provenance: String,
    sha256: String,
}
impl Manifest {
    fn verify(&self, engine: &Engine) -> FResult<()> {
        if engine.store_location_id() != self.store_location_id
            || engine.workspace_id().as_deref() != Some(&self.workspace_id)
        {
            return Err(FoundryError::Conflict(
                "restored store identity differs from the manifest".into(),
            ));
        }
        engine.verify_restored_decision(
            crate::task_context::Scope {
                workspace_id: &self.workspace_id,
                task_id: &self.task_id,
                expected_revision: self.task_revision,
            },
            &self.entry_id,
            &self.author,
            &self.provenance,
            &self.sha256,
        )
    }
}

/// The expected decision comes from a saved original view, independently of
/// the copy being opened. The manifest carries the proof, not its private text.
pub(crate) fn verified_manifest(
    engine: &Engine,
    entry_id: String,
    bytes: &[u8],
) -> FResult<serde_json::Value> {
    #[derive(Deserialize)]
    struct OriginalView {
        workspace_id: String,
        task_id: String,
        revision: u64,
        entries: Vec<OriginalEntry>,
    }
    #[derive(Deserialize)]
    struct OriginalEntry {
        id: String,
        kind: String,
        representation: String,
        author: String,
        provenance: String,
        sha256: String,
        text: String,
    }
    let invalid = |msg: &str| FoundryError::InvalidArgument(msg.into());
    let original: OriginalView = serde_json::from_slice(bytes)
        .map_err(|_| invalid("expected a saved original task render on stdin"))?;
    let entry = original
        .entries
        .into_iter()
        .find(|e| e.id == entry_id)
        .ok_or_else(|| invalid("decision missing from the supplied original view"))?;
    if entry.kind != "decision"
        || entry.representation != "original"
        || crate::digest(entry.text.as_bytes()) != entry.sha256
    {
        return Err(invalid(
            "expected an original decision with matching text and digest",
        ));
    }
    let proof = Manifest {
        store: engine.directory().to_owned(),
        store_location_id: engine.store_location_id(),
        workspace_id: original.workspace_id,
        task_id: original.task_id,
        task_revision: original.revision,
        entry_id,
        author: entry.author,
        provenance: entry.provenance,
        sha256: entry.sha256,
    };
    proof.verify(engine)?;
    Ok(serde_json::to_value(proof)?)
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Request {
    Describe {},
    Select {
        expected_location_id: String,
        target_location_id: String,
    },
}

pub(super) struct Stores {
    pub(super) restored: AResult<Arc<Shared>>,
    proof: Manifest,
    original_id: String,
    selected: AtomicBool,
}
/// The store new sessions are served: the restored one once it is selected.
pub(super) fn selected(original: &Arc<Shared>, stores: Option<&Arc<Stores>>) -> Arc<Shared> {
    stores
        .filter(|stores| stores.restored_selected())
        .and_then(|stores| stores.restored.as_ref().ok())
        .map_or_else(|| Arc::clone(original), Arc::clone)
}

impl Stores {
    pub(super) fn open(
        original: ServerOptions,
        path: &Path,
        shutdown: CancellationToken,
    ) -> AResult<(Arc<Shared>, Arc<Self>)> {
        let invalid = |s: &str| FoundryError::InvalidArgument(s.to_owned());
        let file = std::fs::File::open(path).map_err(FoundryError::from)?;
        if !file.metadata().map_err(FoundryError::from)?.is_file() {
            return Err(invalid("desktop restore manifest must be a regular file").into());
        }
        let mut bytes = Vec::new();
        file.take(16_385)
            .read_to_end(&mut bytes)
            .map_err(FoundryError::from)?;
        if bytes.len() > 16_384 {
            return Err(invalid("desktop restore manifest exceeds 16 KiB").into());
        }
        let proof: Manifest = serde_json::from_slice(&bytes)
            .map_err(|_| invalid("invalid desktop restore manifest"))?;
        if !original.experimental_task_context
            || !proof.store.is_absolute()
            || !crate::is_lower_hex(&proof.sha256, 64)
        {
            return Err(invalid("desktop restore requires task context, an absolute restored path and a decision digest").into());
        }
        let primary = original.store.canonicalize().map_err(FoundryError::from)?;
        let original_id = crate::digest(primary.as_os_str().as_encoded_bytes());
        if !crate::is_lower_hex(&proof.store_location_id, 64)
            || proof.store_location_id == original_id
        {
            return Err(
                invalid("restore manifest must identify a different store location").into(),
            );
        }
        let recovery_options = (|| -> AResult<ServerOptions> {
            let path = proof.store.canonicalize().map_err(FoundryError::from)?;
            if path.starts_with(&primary)
                || primary.starts_with(&path)
                || crate::digest(path.as_os_str().as_encoded_bytes()) != proof.store_location_id
            {
                return Err(invalid(
                    "expected a distinct restored directory at the verified location",
                )
                .into());
            }
            for reference in &original.references {
                if reference
                    .store
                    .canonicalize()
                    .is_ok_and(|r| path.starts_with(&r) || r.starts_with(&path))
                {
                    return Err(
                        invalid("restore directory overlaps an admitted reference store").into(),
                    );
                }
            }
            Ok(ServerOptions {
                store: path,
                root: original.root.clone(),
                budget: original.budget.clone(),
                no_memory: original.no_memory,
                memory_read_only: original.memory_read_only,
                experimental_behavior_context: original.experimental_behavior_context,
                experimental_task_context: true,
                retrieval_trace_dir: None,
                references: Vec::new(),
                watch: false,
                semantic: None,
                knowledge: None,
                model_resources: None,
                policy: None,
            })
        })();
        // The primary and its references acquire their locks first. Even a
        // recovery directory containing a hard link to a live database cannot
        // displace a store that the original configuration already owns.
        // Desktop stores are served only by the HTTP owner.
        let primary = open_owner(original, shutdown.clone(), "streamable_http")?;
        if proof.workspace_id != primary.meta[0].workspace_id {
            return Err(FoundryError::WrongWorkspace.into());
        }
        let restored = recovery_options.and_then(|o| open_owner(o, shutdown, "streamable_http"));
        Ok((
            primary,
            Arc::new(Self {
                restored,
                proof,
                original_id,
                selected: AtomicBool::new(false),
            }),
        ))
    }
    pub(super) fn restored_selected(&self) -> bool {
        self.selected.load(Ordering::SeqCst)
    }
    fn location(&self, restored: bool) -> &str {
        if restored {
            &self.proof.store_location_id
        } else {
            &self.original_id
        }
    }
    /// `admitted_decision` is the manifest's proof, fixed when the copy was
    /// admitted, never the copy's current notebook. Whether that notebook is
    /// still at the admitted revision with that decision is read from the copy
    /// now; any edit there makes it false, as it makes a later select refuse.
    fn describe(
        &self,
        restored_session: bool,
        selected: bool,
        copy: Option<Result<(), OpError>>,
    ) -> serde_json::Value {
        let (unchanged, check_error) = match copy {
            None => (serde_json::Value::Null, None),
            Some(Ok(())) => (json!(true), None),
            Some(Err(OpError::Core(FoundryError::Conflict(_) | FoundryError::NotFound))) => {
                (json!(false), None)
            }
            Some(Err(OpError::Busy)) => (serde_json::Value::Null, Some("busy")),
            Some(Err(OpError::Core(e))) => (serde_json::Value::Null, Some(e.code())),
        };
        json!({"session_location_id":self.location(restored_session),"selected_location_id":self.location(selected),
            "original_location_id":self.original_id,"restored_location_id":self.proof.store_location_id,"workspace_id":self.proof.workspace_id,
            "restore_open_error":self.restored.as_ref().err().map(|e|e.code()),"admitted_decision":{"task_id":self.proof.task_id,"revision":self.proof.task_revision,"entry_id":self.proof.entry_id,"author":self.proof.author,"sha256":self.proof.sha256},
            "restored_unchanged_since_admission":unchanged,"restored_check_error":check_error})
    }
    /// Re-read the admitted decision in the copy; `None` when it never opened.
    /// The copy's slot is tried without waiting, so a busy copy reports `busy`.
    async fn recheck(
        self: &Arc<Self>,
        ctx: &RequestContext<RoleServer>,
        guard: Option<Arc<AdmissionGuard>>,
    ) -> Option<Result<(), OpError>> {
        let owner = self.restored.as_ref().ok()?;
        let stores = self.clone();
        Some(
            run_engine_op(
                owner,
                Instant::now() + READ_DEADLINE,
                Some(ctx.ct.clone()),
                guard,
                move |engines, _control| {
                    stores
                        .proof
                        .verify(engines[0].as_ref().expect("primary engine"))
                },
            )
            .await,
        )
    }
    pub(super) async fn handle(
        self: Arc<Self>,
        request: Request,
        session: bool,
        ctx: &RequestContext<RoleServer>,
        guard: Option<Arc<AdmissionGuard>>,
    ) -> CallToolResult {
        let Request::Select {
            expected_location_id,
            target_location_id,
        } = request
        else {
            let copy = self.recheck(ctx, guard).await;
            return text_result(response::compact_json(&self.describe(
                session,
                self.restored_selected(),
                copy,
            )));
        };
        let restored = target_location_id == self.proof.store_location_id;
        if !restored && target_location_id != self.original_id {
            return error_result(
                "invalid_argument",
                "target is not an admitted desktop store",
                false,
            );
        }
        let expected = expected_location_id == self.proof.store_location_id;
        if !expected && expected_location_id != self.original_id {
            return error_result("invalid_argument", "unknown expected location", false);
        }
        let select = move |store: &Self| {
            store
                .selected
                .compare_exchange(expected, restored, Ordering::SeqCst, Ordering::SeqCst)
                .map(|_| ())
                .map_err(|_| {
                    FoundryError::Conflict("desktop selection changed; describe and retry".into())
                })
        };
        // Recheck the evidence and publish the restored selection under its
        // engine slot. Returning home works even when that copy is busy or edited.
        let result = if restored {
            let stores = self.clone();
            let owner = match &self.restored {
                Ok(owner) => owner,
                Err(e) => {
                    return error_result(
                        e.code(),
                        "restored owner unavailable; verify admission and restart the project owner",
                        false,
                    );
                }
            };
            run_op(
                owner,
                Instant::now() + READ_DEADLINE,
                Some(ctx.ct.clone()),
                guard,
                false,
                move |engines, control| {
                    stores
                        .proof
                        .verify(engines[0].as_ref().expect("primary engine"))?;
                    control.check()?;
                    select(&stores)
                },
            )
            .await
        } else {
            match select(&self) {
                // Going home is never blocked by the copy; its state is still reported.
                Ok(()) => {
                    let copy = self.recheck(ctx, guard).await;
                    return text_result(response::compact_json(
                        &self.describe(session, false, copy),
                    ));
                }
                Err(e) => Err(OpError::from(e)),
            }
        };
        match result {
            // The proof was just re-verified in the copy under the same slot.
            Ok(()) => text_result(response::compact_json(&self.describe(
                session,
                true,
                Some(Ok(())),
            ))),
            Err(e) => foundry_error_result(&e),
        }
    }
}
