//! Discovery for a notebook/memory reader. Execution, including the refusal for a
//! cached write, remains with the normal request parsers and their write classifiers.
use rmcp::model::JsonObject;
use serde_json::{Value, json};

/// Each command uses the same field types and bounds as the full catalog. The
/// two slices are its required and optional arguments inside `command`.
const READ_COMMANDS: &[(&str, &[&str], &[&str])] = &[
    ("list", &[], &["after_id", "recent"]),
    ("review_brief", &[], &["offset", "if_sha256"]),
    ("find_decisions", &["text"], &["feature_title", "core_only"]),
    ("source_review", &["text"], &["after_id"]),
    ("proposal_impact", &[], &[]),
    (
        "change_brief",
        &[],
        &[
            "reader_view",
            "include_code",
            "include_sha256",
            "if_sha256",
            "after_id",
            "memory_id",
        ],
    ),
    ("connections", &["entry_id"], &[]),
    (
        "decision_uses",
        &["expected_revision", "entry_id"],
        &["after_id"],
    ),
    ("advise", &["action_key", "max_bytes"], &[]),
    (
        "review",
        &["expected_revision", "paths", "finishing", "max_bytes"],
        &["assertions"],
    ),
    (
        "search",
        &["expected_revision", "query", "limit", "max_bytes"],
        &["include_history", "after_id"],
    ),
    ("inspect", &[], &[]),
    ("peek", &["entry_id", "offset", "bytes"], &[]),
    ("render", &["max_bytes"], &[]),
    ("recheck_card", &["card", "card_sha256"], &[]),
];

pub(super) fn task_schema(schema: &mut JsonObject) {
    let names: Vec<_> = READ_COMMANDS.iter().map(|&(name, _, _)| name).collect();
    // Keep the existing workspace vs notebook scope, dropping absent operations.
    schema["allOf"][0]["if"]["properties"]["command"]["properties"]["op"]["enum"]
        .as_array_mut()
        .expect("workspace operations")
        .retain(|op| op.as_str().is_some_and(|name| names.contains(&name)));

    let cmd = &mut schema["properties"]["command"];
    let fields = cmd["properties"].as_object_mut().expect("command fields");
    fields.retain(|key, _| {
        key == "op"
            || READ_COMMANDS.iter().any(|(_, required, optional)| {
                required.contains(&key.as_str()) || optional.contains(&key.as_str())
            })
    });
    fields["op"]["enum"] = json!(names);
    fields["text"]["description"] = json!("The operator’s question in their own words.");
    fields["reader_view"]["description"] =
        json!("Include the evidence and source key for a reader.");

    let mut conditions = Vec::new();
    for &(op, required, optional) in READ_COMMANDS {
        let mut shape = json!({});
        if !required.is_empty() {
            shape["required"] = json!(required);
        }
        // op itself is already required. Without optional arguments the
        // required names and exact property count close the command shape.
        if optional.is_empty() {
            shape["maxProperties"] = json!(1 + required.len());
        } else {
            let allowed: Vec<_> = std::iter::once(&"op")
                .chain(required)
                .chain(optional)
                .collect();
            shape["propertyNames"] = json!({"enum":allowed});
        }
        if op == "list" {
            shape["if"] = json!({"required":["recent"],"properties":{"recent":{"const":true}}});
            shape["then"] = json!({"not":{"required":["after_id"]}});
        }
        conditions.push(json!({"if":{"properties":{"op":{"const":op}}},"then":shape}));
    }
    let query_bytes = crate::task_context::TASK_QUERY_BYTES;
    conditions.push(json!({
        "if":{"properties":{"op":{"enum":["search","review","advise"]}}},
        "then":{"properties":{"max_bytes":{"minimum":query_bytes.start(),"maximum":query_bytes.end()}}}
    }));
    cmd["allOf"] = Value::Array(conditions);
}

pub(super) fn memory_schema(schema: &mut JsonObject) {
    let fields = schema["properties"].as_object_mut().expect("memory fields");
    fields.retain(|key, _| matches!(key.as_str(), "op" | "workspace_id" | "id" | "ids" | "query"));
    fields["op"] = json!({"enum":["get","search","archive_status"]});
    // op, workspace_id and exactly one operation-specific argument.
    schema.insert("maxProperties".into(), json!(3));
    schema.insert("oneOf".into(), json!([
        {"properties":{"op":{"const":"get"}}, "required":["id"]},
        {"properties":{"op":{"const":"search"}}, "required":["query"]},
        {"properties":{"op":{"const":"archive_status"}}, "oneOf":[{"required":["id"]},{"required":["ids"]}]}
    ]));
}
