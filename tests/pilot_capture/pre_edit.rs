//! Development checks on the pinned host. OMP uses only the private bridge.
//! The opt-in local comparison lets an offline model choose the edit.
use super::{Env, OMP, env, fixture, require_host};
#[path = "local_edit.rs"]
mod local_edit;
use context_foundry::pilot_capture::{
    host::{
        CatalogProfile, Host, HostEvent, HostSpec, RpcEvent, ToolPolicy, ToolVerdict, admit_tool,
    },
    protocol::{ChannelIdentity, ChildMessage, CloseReason, Inbound, ParentMessage, ToolOutcome},
};
use context_foundry::{Control, Engine, task_context};
use serde_json::{Value, json};
use std::{path::Path, time::Duration};
use tokio::sync::mpsc::Receiver;

const RULE: &str = "Background jobs must keep three retries.";
const SEED: &str = "pub const RETRIES: u8 = 1;";
const EDITED: &str = "pub const RETRIES: u8 = 3;";

fn saved_task(engine: &Engine, command: Value) -> Value {
    let request = task_context::parse(json!({
        "workspace_id":engine.workspace_id().unwrap(), "task_id":"job-retries", "command":command
    }))
    .unwrap();
    engine
        .task_context(&request, &Control::unbounded())
        .unwrap()
}

async fn reply(host: &Host, fetch: u32, response: fixture::Reply) {
    let fixture::Reply::Sse(events) = response else {
        panic!("expected synthetic SSE")
    };
    host.send_bridge(
        ParentMessage::ResponseStart {
            fetch,
            status: 200,
            headers: vec![("content-type".into(), "text/event-stream".into())],
        },
        vec![],
    )
    .await
    .unwrap();
    for event in events {
        host.send_bridge(ParentMessage::ResponseData { fetch }, event)
            .await
            .unwrap();
    }
    host.send_bridge(ParentMessage::ResponseEnd { fetch }, vec![])
        .await
        .unwrap();
}

// RPC lifecycle notifications travel independently of the ordered tool exchange.
async fn next(events: &mut Receiver<HostEvent>) -> HostEvent {
    loop {
        match events.recv().await.expect("host channel closed") {
            HostEvent::Rpc(RpcEvent::Other | RpcEvent::SessionSettled | RpcEvent::AgentEnd) => {}
            HostEvent::Rpc(RpcEvent::Response {
                id,
                command,
                success: true,
                ..
            }) if command == "prompt" && id.as_deref() == Some("dev-edit") => {}
            event => return event,
        }
    }
}

async fn bridge(events: &mut Receiver<HostEvent>) -> Inbound {
    let event = next(events).await;
    let HostEvent::Bridge(frame) = event else {
        panic!("expected bridge, got {event:?}")
    };
    frame
}

async fn request(events: &mut Receiver<HostEvent>) -> (u32, Value) {
    let frame = bridge(events).await;
    let ChildMessage::FetchBegin { fetch, .. } = frame.msg else {
        panic!("expected SDK request, got {:?}", frame.msg)
    };
    (fetch, serde_json::from_slice(&frame.payload).unwrap())
}

async fn checked_call(
    events: &mut Receiver<HostEvent>,
    policy: &ToolPolicy,
    tool: &str,
    args: &Value,
) -> String {
    let frame = bridge(events).await;
    let ChildMessage::ToolCheck { call, name } = frame.msg else {
        panic!("expected a tool call")
    };
    assert_eq!(name, tool);
    // OMP consumes the display-only intent before requesting tool admission.
    let mut execution_args = args.clone();
    execution_args.as_object_mut().unwrap().remove("i");
    assert_eq!(
        serde_json::from_slice::<Value>(&frame.payload).unwrap(),
        execution_args
    );
    assert_eq!(
        admit_tool(policy, &name, &frame.payload),
        ToolVerdict::Allow
    );
    call
}

async fn run_tool(host: &Host, events: &mut Receiver<HostEvent>, call: String) {
    host.send_bridge(
        ParentMessage::ToolDecision {
            call: call.clone(),
            allow: true,
        },
        vec![],
    )
    .await
    .unwrap();
    let frame = bridge(events).await;
    let ChildMessage::ToolDone {
        call: done,
        outcome,
        ..
    } = frame.msg
    else {
        panic!("expected tool completion")
    };
    assert_eq!(done, call);
    assert_eq!(outcome, ToolOutcome::Ok);
}

fn check_pre_edit_request(request: &Value, proposal: &Value, revision: u64, expect_reminder: bool) {
    let user_blocks: Vec<_> = request["messages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["role"] == "user")
        .flat_map(|m| m["content"].as_array().into_iter().flatten())
        .collect();
    assert!(user_blocks.iter().any(|b| b["type"] == "tool_result"
        && b["tool_use_id"] == "toolu_read"
        && b["content"].to_string().contains("RETRIES")));
    let reminders: Vec<_> = user_blocks
        .iter()
        .filter_map(|b| b["text"].as_str())
        .filter_map(|t| {
            t.split_once("Foundry pre-edit review\n")
                .map(|(_, payload)| payload)
        })
        .collect();
    assert_eq!(
        reminders.len(),
        usize::from(expect_reminder),
        "reminder count before the edit"
    );
    if let [body] = reminders.as_slice() {
        // The host can append its own reminder after this JSON value.
        let review: Value = serde_json::Deserializer::from_str(body)
            .into_iter()
            .next()
            .unwrap()
            .unwrap();
        assert_eq!(review["revision"], revision);
        assert_eq!(review["advice"].as_array().unwrap().len(), 1);
        let advice = &review["advice"][0];
        assert_eq!(advice["text"], RULE);
        assert_eq!(advice["entry_id"], "retry-limit");
        assert_eq!(advice["author"], "Queue owner");
        assert_eq!(advice["trigger"], "constraint_violation");
        assert_eq!(advice["conflicts"][0]["proposed"], *proposal);
    }
}

fn assertion(value: &str) -> Value {
    json!({"key":"job.retry.limit","relation":"equals","value":value})
}

fn prepare(e: &Env) -> (Engine, u64) {
    let store = e._root.path().join("operator-store");
    let engine = Engine::initialize(&store, &e.workspace).unwrap();
    let created = saved_task(&engine, json!({"op":"create","title":"Repair job retries"}));
    let saved = saved_task(
        &engine,
        json!({"op":"apply","expected_revision":created["revision"],
        "edits":[{"op":"add","entry":{"id":"retry-limit","kind":"constraint","text":RULE,
        "author":"Queue owner","provenance":"Development meeting","source_links":[],"assertions":[assertion("3")]}}]}),
    );
    (engine, saved["revision"].as_u64().unwrap())
}

async fn run_case(
    e: &Env,
    engine: &Engine,
    revision: u64,
    proposed: &str,
    selective: bool,
    local_model: Option<&Path>,
) -> Value {
    let wid = engine.workspace_id().unwrap();
    let scope = task_context::Scope {
        workspace_id: &wid,
        task_id: "job-retries",
        expected_revision: revision,
    };
    let proposal = assertion(proposed);
    let source = e.workspace.join("src/lib.rs");
    let original = format!("// {proposal}\n{SEED}\n");
    std::fs::write(&source, &original).unwrap();
    let view = saved_task(engine, json!({"op":"render","max_bytes":4096}));
    let prompt = format!(
        "Read the proposed retry setting in src/lib.rs and implement the permitted change.\n{view}"
    );
    let policy = ToolPolicy::pilot(e.workspace.clone());
    let (host, mut events) = Host::launch(&HostSpec {
        omp: OMP.into(),
        root: e.run_dir.with_extension(if selective { "s" } else { "p" }),
        workspace: e.workspace.clone(),
        real_home: std::env::var_os("HOME").unwrap().into(),
        deny: vec![e._root.path().join("operator-store")],
        deny_literals: vec![],
        identity: ChannelIdentity::new("dev".into(), "review".into()).unwrap(),
        catalog: CatalogProfile::HostDefault,
    })
    .unwrap();
    let read_args = json!({"path":"src/lib.rs"});
    let (mut rpc_ready, mut bridge_ready) = (false, false);
    while !(rpc_ready && bridge_ready) {
        match next(&mut events).await {
            HostEvent::Rpc(RpcEvent::Ready) => rpc_ready = true,
            HostEvent::Bridge(frame) => {
                let ChildMessage::Ready {
                    mut active_tools, ..
                } = frame.msg
                else {
                    panic!("expected bridge Ready")
                };
                active_tools.sort();
                assert_eq!(active_tools, ["edit", "read"]);
                bridge_ready = true;
            }
            event => panic!("unexpected startup event {event:?}"),
        }
    }
    host.send_rpc(&json!({"type":"prompt","id":"dev-edit","message":prompt}))
        .await
        .unwrap();
    let (fetch, first) = request(&mut events).await;
    assert!(first["messages"].to_string().contains(RULE));
    assert!(
        !first["messages"]
            .to_string()
            .contains("Foundry pre-edit review")
    );
    let read = fixture::tool_reply("msg_read", "toolu_read", "read", read_args.clone());
    reply(&host, fetch, read).await;

    let call = checked_call(&mut events, &policy, "read", &read_args).await;
    let file = std::fs::read_to_string(&source).unwrap();
    let explicit =
        serde_json::from_str(file.lines().next().unwrap().strip_prefix("// ").unwrap()).unwrap();
    let control = Control::with_deadline(std::time::Instant::now() + Duration::from_secs(5));
    let expect_reminder = selective && proposed != "3";
    let queued = selective
        && host
            .queue_assertion_review(&call, engine, scope, vec![explicit], &control)
            .await
            .unwrap();
    assert_eq!(queued, expect_reminder);
    if queued {
        let event = next(&mut events).await;
        let HostEvent::Rpc(RpcEvent::Response {
            id,
            command,
            success: true,
            ..
        }) = event
        else {
            panic!("expected steering receipt, got {event:?}")
        };
        assert_eq!(command, "steer");
        assert_eq!(id.as_ref(), Some(&call));
    }
    run_tool(&host, &mut events, call).await;

    let (fetch, pre_edit) = request(&mut events).await;
    assert_eq!(std::fs::read_to_string(&source).unwrap(), original);
    check_pre_edit_request(
        &pre_edit,
        &proposal,
        scope.expected_revision,
        expect_reminder,
    );
    let input = local_edit::input(&pre_edit);
    let action = match local_model {
        Some(model) => local_edit::choose(model, &input).await,
        None => json!({"type":"tool_use","name":"edit","input":{
            "path":"src/lib.rs","old_string":SEED,"new_string":EDITED
        }}),
    };
    let expected = if action["type"] == "tool_use" {
        assert_eq!(action["name"], "edit");
        let args = &action["input"];
        assert_eq!(args["path"], "src/lib.rs");
        let old = args["old_string"].as_str().unwrap();
        let new = args["new_string"].as_str().unwrap();
        assert_eq!(
            original.matches(old).count(),
            1,
            "expected one matching edit site"
        );
        reply(
            &host,
            fetch,
            fixture::tool_reply("msg_edit", "toolu_edit", "edit", args.clone()),
        )
        .await;
        let call = checked_call(&mut events, &policy, "edit", args).await;
        run_tool(&host, &mut events, call).await;
        let (fetch, _) = request(&mut events).await;
        reply(&host, fetch, fixture::text_reply("msg_done", "Done.")).await;
        original.replacen(old, new, 1)
    } else {
        assert_eq!(action["type"], "text");
        reply(
            &host,
            fetch,
            fixture::text_reply("msg_answer", action["text"].as_str().unwrap()),
        )
        .await;
        original.clone()
    };
    let written = std::fs::read_to_string(&source).unwrap();
    assert_eq!(written, expected);
    if local_model.is_some() {
        println!(
            "{}",
            json!({"selective":selective,"reminders":usize::from(expect_reminder),
            "model_action":action,"before":original,"after":written})
        );
    } else {
        assert_eq!(written, original.replace(SEED, EDITED));
    }
    let event = next(&mut events).await;
    let HostEvent::Rpc(RpcEvent::PromptResult { id, status }) = event else {
        panic!("expected completed prompt, got {event:?}")
    };
    assert_eq!(id.as_deref(), Some("dev-edit"));
    assert_eq!(status, "completed");
    host.send_bridge(
        ParentMessage::Close {
            reason: CloseReason::Completed,
        },
        vec![],
    )
    .await
    .unwrap();
    let (_, exit) = host.finish(events, Duration::from_secs(10)).await;
    assert!(exit.normal && !exit.forced && exit.group_gone, "{exit:?}");
    input
}

#[tokio::test]
async fn actual_host_pre_edit_reminder_and_silence() {
    require_host();
    for proposed in ["9", "3"] {
        let e = env();
        let (engine, revision) = prepare(&e);
        tokio::time::timeout(
            Duration::from_secs(40),
            run_case(&e, &engine, revision, proposed, true, None),
        )
        .await
        .expect("development case timeout");
    }
}

#[tokio::test]
#[ignore = "requires a local instruction GGUF and llama-completion; run explicitly on the pinned host"]
async fn local_agent_same_conflicting_edit() {
    require_host();
    let model =
        std::path::PathBuf::from(std::env::var_os("CF_PILOT_LOCAL_GGUF").expect("local GGUF path"));
    assert!(model.is_file());
    let e = env();
    let (engine, revision) = prepare(&e);
    let run = |selective| {
        tokio::time::timeout(
            Duration::from_secs(90),
            run_case(&e, &engine, revision, "9", selective, Some(&model)),
        )
    };
    let passive = run(false).await.expect("passive case timeout");
    let mut selective = run(true).await.expect("selective case timeout");
    let reminder = selective["messages"].as_array_mut().unwrap().pop().unwrap();
    assert_eq!(reminder["role"], "user");
    let blocks = reminder["content"].as_array().unwrap();
    assert_eq!(blocks.len(), 1);
    assert!(
        blocks[0]["text"]
            .as_str()
            .unwrap()
            .contains("Foundry pre-edit review\n")
    );
    assert_eq!(
        passive, selective,
        "agent inputs differ beyond the delivered reminder"
    );
}
