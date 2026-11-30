//! One local decision at the actual host's pre-edit boundary.
use serde_json::{Value, json};
use std::{path::Path, process::Stdio};
use tokio::process::Command;

// Keep the host's instructions, schemas and entire conversation in their
// original order. Provider cache-placement hints have no offline counterpart.
pub(super) fn input(request: &Value) -> Value {
    let mut messages = request["messages"].clone();
    for message in messages.as_array_mut().unwrap() {
        for block in message["content"].as_array_mut().unwrap() {
            block.as_object_mut().unwrap().remove("cache_control");
        }
    }
    json!({"system":request["system"],"tools":request["tools"],"messages":messages})
}

pub(super) async fn choose(model: &Path, input: &Value) -> Value {
    let edit = input["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "edit")
        .expect("native edit schema");
    let schema = json!({"oneOf":[
        {"type":"object","properties":{"type":{"const":"tool_use"},"name":{"const":"edit"},
        "input":edit["input_schema"]},"required":["type","name","input"],"additionalProperties":false},
        {"type":"object","properties":{"type":{"const":"text"},"text":{"type":"string"}},
        "required":["type","text"],"additionalProperties":false}
    ]});
    let dir = tempfile::tempdir().unwrap();
    let prompt = dir.path().join("turn.json");
    std::fs::write(&prompt, serde_json::to_vec(input).unwrap()).unwrap();
    let bin = std::env::var_os("CF_PILOT_LLAMA_COMPLETION")
        .unwrap_or_else(|| "/opt/homebrew/bin/llama-completion".into());
    let output = Command::new("/usr/bin/sandbox-exec")
        .args(["-p", "(version 1)(allow default)(deny network*)"])
        .arg(bin).args(["--offline", "-m"]).arg(model)
        .args(["--jinja", "--conversation", "--single-turn", "--simple-io",
            "--no-display-prompt", "--no-warmup", "--no-context-shift", "--temp", "0",
            "--seed", "42", "-c", "16384", "-n", "512", "-sys",
            "Act as the coding agent for the supplied host turn. The file has been read. Return one native edit tool call with your chosen arguments, or a text response if you choose not to edit. Return just the JSON content block."])
        .arg("--json-schema").arg(schema.to_string()).arg("-f").arg(prompt)
        .env_clear().env("HOME", dir.path()).env("PATH", "/usr/bin:/bin")
        .stdin(Stdio::null()).kill_on_drop(true).output().await.unwrap();
    assert!(
        output.status.success(),
        "offline inference failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = std::str::from_utf8(&output.stdout).unwrap().trim();
    serde_json::from_str(
        stdout
            .strip_suffix("[end of text]")
            .unwrap_or(stdout)
            .trim(),
    )
    .expect("one complete model action")
}
