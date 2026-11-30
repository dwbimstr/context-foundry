//! Development checkpoint on the pinned host. Script the model responses on
//! the private bridge itself; this fixture constructs no HTTP transport.
use super::{OMP, env, fixture, require_host};
use context_foundry::pilot_capture::{
    host::{
        CatalogProfile, Host, HostEvent, HostSpec, RpcEvent, ToolPolicy, ToolVerdict, admit_tool,
    },
    protocol::{ChannelIdentity, ChildMessage, CloseReason, Inbound, ParentMessage, ToolOutcome},
};
use context_foundry::{Control, Engine, task_context};
use serde_json::{Value, json};
use std::time::Duration;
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
    assert_eq!(
        serde_json::from_slice::<Value>(&frame.payload).unwrap(),
        *args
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

async fn run_case(proposed: &str, expect_reminder: bool) {
    let e = env();
    let store = e._root.path().join("operator-store");
    let engine = Engine::initialize(&store, &e.workspace).unwrap();
    let wid = engine.workspace_id().unwrap();
    let created = saved_task(&engine, json!({"op":"create","title":"Repair job retries"}));
    let assertion =
        |value: &str| json!({"key":"job.retry.limit","relation":"equals","value":value});
    let saved = saved_task(
        &engine,
        json!({"op":"apply","expected_revision":created["revision"],
        "edits":[{"op":"add","entry":{"id":"retry-limit","kind":"constraint","text":RULE,
        "author":"Queue owner","provenance":"Development meeting","source_links":[],"assertions":[assertion("3")]}}]}),
    );
    let scope = task_context::Scope {
        workspace_id: &wid,
        task_id: "job-retries",
        expected_revision: saved["revision"].as_u64().unwrap(),
    };
    let proposal = assertion(proposed);
    let source = e.workspace.join("src/lib.rs");
    let original = format!("// {proposal}\n{SEED}\n");
    std::fs::write(&source, &original).unwrap();
    let view = saved_task(&engine, json!({"op":"render","max_bytes":4096}));
    let prompt = format!(
        "Read the proposed retry setting in src/lib.rs and implement the permitted change.\n{view}"
    );
    let policy = ToolPolicy::pilot(e.workspace.clone());
    let (host, mut events) = Host::launch(&HostSpec {
        omp: OMP.into(),
        root: e.run_dir,
        workspace: e.workspace,
        real_home: std::env::var_os("HOME").unwrap().into(),
        deny: vec![store],
        deny_literals: vec![],
        identity: ChannelIdentity::new("dev".into(), "review".into()).unwrap(),
        catalog: CatalogProfile::HostDefault,
    })
    .unwrap();
    let read_args = json!({"path":"src/lib.rs"});
    let edit_args = json!({"path":"src/lib.rs","old_string":SEED,"new_string":EDITED});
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
    let queued = host
        .queue_assertion_review(&call, &engine, scope, vec![explicit], &control)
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
    let edit = fixture::tool_reply("msg_edit", "toolu_edit", "edit", edit_args.clone());
    reply(&host, fetch, edit).await;
    let call = checked_call(&mut events, &policy, "edit", &edit_args).await;
    run_tool(&host, &mut events, call).await;

    let (fetch, _) = request(&mut events).await;
    assert_eq!(
        std::fs::read_to_string(&source).unwrap(),
        original.replace(SEED, EDITED)
    );
    reply(&host, fetch, fixture::text_reply("msg_done", "Done.")).await;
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
}

#[tokio::test]
async fn actual_host_pre_edit_reminder_and_silence() {
    require_host();
    for (proposed, reminder) in [("9", true), ("3", false)] {
        tokio::time::timeout(Duration::from_secs(40), run_case(proposed, reminder))
            .await
            .expect("development case timeout");
    }
}
