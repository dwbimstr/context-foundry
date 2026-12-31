//! The coding-agent profile through the real binary: a shared owner, the stdio
//! bridge a host launches and the hook processes it runs (openspec change
//! coding-agent-profile).
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_foundry");
const TOKEN_ENV: &str = "FOUNDRY_CODING_AGENT_TEST_TOKEN";
const TOKEN: &str = "coding-agent-test-token";

const POSITION: &str = "package token\n\n// Before reports whether p is before u.\nfunc (p Pos) Before(u Pos) bool {\n\treturn u.Line > p.Line\n}\n\nfunc (s Span) Before(u Span) bool {\n\treturn s.End < u.Start\n}\n\nfunc (p Pos) String() string {\n\treturn \"pos\"\n}\n";
const NODES: &str = "package printer\n\nfunc Less(a, b Pos) bool {\n\treturn a.Before(b)\n}\n\nfunc Window(c, next Pos) bool {\n\treturn c.Before(next)\n}\n\nfunc Width() int {\n\treturn 80\n}\n";
const RULE: &str = "Formatting compares positioned locations by line, then column.";
const INSIDE: &str = "\treturn u.Line > p.Line\n";

fn run(store: &Path, args: &[&str], stdin: &str) -> (bool, String) {
    let mut child = Command::new(BIN)
        .arg("--store")
        .arg(store)
        .args(args)
        .env(TOKEN_ENV, TOKEN)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A command that reads no stdin may already have closed it.
    let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
    let out = child.wait_with_output().unwrap();
    (
        out.status.success(),
        String::from_utf8(out.stdout).unwrap() + &String::from_utf8(out.stderr).unwrap(),
    )
}

/// One MCP client over a child's stdin and stdout.
struct Client {
    child: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
    next: u64,
    instructions: String,
}

impl Client {
    fn start(store: &Path, args: &[&str]) -> Self {
        let mut child = Command::new(BIN)
            .arg("--store")
            .arg(store)
            .args(args)
            .env(TOKEN_ENV, TOKEN)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut client = Self {
            input: child.stdin.take(),
            output: BufReader::new(child.stdout.take().unwrap()),
            child,
            next: 0,
            instructions: String::new(),
        };
        let hello: Value = serde_json::from_str(&client.rpc(
            "initialize",
            json!({"protocolVersion":"2025-06-18","capabilities":{},
                "clientInfo":{"name":"test","version":"1"}}),
        ))
        .unwrap();
        client.instructions = hello["result"]["instructions"].as_str().unwrap().to_owned();
        client.send(&json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
        client
    }

    fn send(&mut self, message: &Value) {
        let input = self.input.as_mut().unwrap();
        writeln!(input, "{message}").unwrap();
        input.flush().unwrap();
    }

    /// The raw reply line.
    fn rpc(&mut self, method: &str, params: Value) -> String {
        self.next += 1;
        let id = self.next;
        self.send(&json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}));
        loop {
            let mut line = String::new();
            assert!(self.output.read_line(&mut line).unwrap() > 0, "{method}");
            if serde_json::from_str::<Value>(&line).unwrap()["id"] == id {
                return line;
            }
        }
    }

    /// The served tools exactly as sent.
    fn tools(&mut self) -> String {
        let line = self.rpc("tools/list", json!({}));
        let start = line.find("\"tools\":").unwrap() + "\"tools\":".len();
        line[start..].trim_end().trim_end_matches('}').to_owned() + "}"
    }

    fn names(&mut self) -> Vec<String> {
        let reply: Value = serde_json::from_str(&self.rpc("tools/list", json!({}))).unwrap();
        let mut names: Vec<_> = reply["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap().to_owned())
            .collect();
        names.sort();
        names
    }

    fn text(&mut self, tool: &str, arguments: Value) -> (bool, String) {
        let reply = self.rpc("tools/call", json!({"name":tool,"arguments":arguments}));
        let reply: Value = serde_json::from_str(&reply).unwrap();
        let result = &reply["result"];
        (
            result["isError"] != true,
            result["content"][0]["text"]
                .as_str()
                .unwrap_or_else(|| panic!("{reply}"))
                .to_owned(),
        )
    }

    fn ok(&mut self, tool: &str, arguments: Value) -> Value {
        let (ok, text) = self.text(tool, arguments);
        assert!(ok, "{tool}: {text}");
        serde_json::from_str(&text).unwrap()
    }

    fn refused(&mut self, tool: &str, arguments: Value) -> String {
        let (ok, text) = self.text(tool, arguments);
        assert!(!ok, "{tool}: {text}");
        text
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        drop(self.input.take());
        let _ = self.child.wait();
    }
}

struct Project {
    _dir: tempfile::TempDir,
    root: PathBuf,
    store: PathBuf,
    owner: Option<Child>,
    port: String,
}

impl Drop for Project {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Project {
    fn new(files: &[(&str, &str)]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap().join("repo");
        for (path, body) in files {
            let file = root.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, body).unwrap();
        }
        let project = Self {
            store: dir.path().join("store"),
            root,
            _dir: dir,
            owner: None,
            port: String::new(),
        };
        let root = project.root.to_str().unwrap();
        let (ok, said) = run(
            &project.store,
            &["bootstrap", "--root", root, "--apply"],
            "",
        );
        assert!(ok, "{said}");
        project
    }

    fn go() -> Self {
        Self::new(&[
            ("hcl/token/position.go", POSITION),
            ("hcl/printer/nodes.go", NODES),
        ])
    }

    fn serve(&mut self, extra: &[&str]) {
        let mut owner = Command::new(BIN)
            .arg("--store")
            .arg(&self.store)
            .arg("mcp")
            .arg("--root")
            .arg(&self.root)
            .args(["--transport", "streamable-http", "--bind", "127.0.0.1:0"])
            .args(["--auth-token-env", TOKEN_ENV, "--advertise-owner"])
            .args(extra)
            .env(TOKEN_ENV, TOKEN)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut line = String::new();
        BufReader::new(owner.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        self.owner = Some(owner);
        let said: Value = serde_json::from_str(&line).unwrap();
        let url = said["listening"].as_str().unwrap();
        self.port = url
            .rsplit(':')
            .next()
            .unwrap()
            .trim_end_matches("/mcp")
            .to_owned();
    }

    fn stop(&mut self) {
        if let Some(mut owner) = self.owner.take() {
            let _ = owner.kill();
            let _ = owner.wait();
        }
    }

    fn agent(&self) -> Client {
        Client::start(
            &self.store,
            &[
                "owner-stdio",
                "--port",
                &self.port,
                "--token-env",
                TOKEN_ENV,
                "--profile",
                "coding-agent",
            ],
        )
    }

    fn desktop(&self) -> Client {
        Client::start(
            &self.store,
            &[
                "owner-stdio",
                "--port",
                &self.port,
                "--token-env",
                TOKEN_ENV,
            ],
        )
    }

    /// What the hook adds for one event; empty when it is silent.
    fn hook(&self, event: &Value) -> String {
        let (ok, said) = run(
            &self.store,
            &["--shared-owner", "agent-hook"],
            &event.to_string(),
        );
        assert!(ok, "{said}");
        if said.is_empty() {
            return said;
        }
        let said: Value = serde_json::from_str(&said).unwrap();
        // Added context and nothing else: no permission decision.
        assert_eq!(said.as_object().unwrap().len(), 1, "{said}");
        let hook = &said["hookSpecificOutput"];
        assert_eq!(hook.as_object().unwrap().len(), 2, "{said}");
        assert_eq!(hook["hookEventName"], event["hook_event_name"]);
        let text = hook["additionalContext"].as_str().unwrap().to_owned();
        assert!(text.len() <= 300, "{}: {text}", text.len());
        text
    }

    fn event(&self, session: &str, name: &str, tool: &str, input: Value, response: Value) -> Value {
        json!({"session_id":session,"cwd":self.root,"hook_event_name":name,"tool_name":tool,
            "tool_input":input,"tool_response":response})
    }

    fn read(&self, session: &str, file: &str, start: usize, count: usize) -> String {
        let path = self.root.join(file);
        self.hook(&self.event(
            session,
            "PostToolUse",
            "Read",
            json!({"file_path":path}),
            json!({"type":"text","file":{"filePath":path,"startLine":start,"numLines":count}}),
        ))
    }

    fn edit(&self, session: &str, file: &str, old: &str, new: &str) -> String {
        self.hook(&self.event(
            session,
            "PreToolUse",
            "Edit",
            json!({"file_path":self.root.join(file),"old_string":old,"new_string":new}),
            Value::Null,
        ))
    }

    fn restarted(&self, session: &str, source: &str) {
        let event = json!({"session_id":session,"hook_event_name":"SessionStart","source":source});
        assert_eq!(self.hook(&event), "");
    }
}

const TOKEN_FILE: &str = "hcl/token/position.go";
const NODES_FILE: &str = "hcl/printer/nodes.go";
const BEFORE: &str = "hcl/token/position.go::Pos.Before";

fn order_rule(client: &mut Client) -> String {
    let saved = client.ok(
        "record_decision",
        json!({"text":RULE,"author":"Project owner","links":[BEFORE]}),
    );
    assert_eq!(saved["outcome"], "saved", "{saved}");
    saved["id"].as_str().unwrap().to_owned()
}

#[test]
fn the_profile_is_small_fixed_and_beside_the_default_catalog() {
    let mut project = Project::go();
    project.serve(&["--experimental-task-context"]);
    let mut agent = project.agent();
    let listed = agent.tools();
    let tools: Vec<Value> = serde_json::from_str(
        listed
            .rfind(']')
            .map(|end| &listed[..=end])
            .unwrap_or_default(),
    )
    .unwrap();
    // What the host puts in the model's prompt for each tool.
    let shown: Vec<Value> = tools
        .iter()
        .map(|t| json!({"name":t["name"],"description":t["description"],"input_schema":t["inputSchema"]}))
        .collect();
    let tokens = context_foundry::response::count_tokens(&agent.instructions)
        + context_foundry::response::count_tokens(&serde_json::to_string(&shown).unwrap());
    assert!(tokens <= 300, "{tokens}");
    assert_eq!(
        agent.names(),
        ["context", "find_decisions", "record_decision"]
    );
    for tool in &tools {
        assert_eq!(tool["_meta"]["anthropic/alwaysLoad"], true, "{tool}");
    }
    // Every tool the instructions name exists, and none that does not.
    assert!(agent.instructions.contains("find_decisions"));
    let mut desktop = project.desktop();
    for name in desktop.names() {
        let served = tools.iter().any(|t| t["name"] == name.as_str());
        let named = agent
            .instructions
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .any(|word| word == name && name.contains('_'));
        assert!(served || !named, "{name}");
    }

    // The same bytes after every tool has been used.
    let instructions = agent.instructions.clone();
    order_rule(&mut agent);
    agent.ok("find_decisions", json!({"query":"compare positions"}));
    agent.text("context", json!({"query":"`Before`"}));
    assert_eq!(agent.tools(), listed);
    let mut second = project.agent();
    assert_eq!(second.tools(), listed);
    assert_eq!(second.instructions, instructions);

    // The default address keeps its own catalog.
    let names = desktop.names();
    for name in ["search", "retrieve", "task_context", "status"] {
        assert!(names.iter().any(|n| n == name), "{names:?}");
    }
    assert!(!names.iter().any(|n| n == "record_decision"), "{names:?}");
    drop((agent, second, desktop));
    project.stop();

    // A stdio session of its own is served the same bytes.
    let root = project.root.to_str().unwrap();
    let mut own = Client::start(
        &project.store,
        &["mcp", "--root", root, "--profile", "coding-agent"],
    );
    assert_eq!(own.tools(), listed);
    assert_eq!(own.instructions, instructions);
    drop(own);

    project.serve(&["--experimental-task-context", "--memory-read-only"]);
    let mut reader = project.agent();
    assert_eq!(reader.names(), ["context", "find_decisions"]);
    drop(reader);
    project.stop();

    // An owner without notebooks has no profile to bridge to.
    project.serve(&[]);
    let (ok, said) = run(
        &project.store,
        &[
            "owner-stdio",
            "--port",
            &project.port,
            "--token-env",
            TOKEN_ENV,
            "--profile",
            "coding-agent",
        ],
        "",
    );
    assert!(
        !ok && said.contains("does not serve the coding-agent profile"),
        "{said}"
    );
}

#[test]
fn a_rule_arrives_once_with_the_code_it_governs() {
    let mut project = Project::go();
    project.serve(&["--experimental-task-context"]);
    let mut agent = project.agent();

    // No rule yet, and none for code no rule reaches.
    assert_eq!(project.read("s", TOKEN_FILE, 1, 20), "");
    let id = order_rule(&mut agent);
    assert_eq!(project.read("s", NODES_FILE, 1, 20), "");
    assert_eq!(project.read("s", TOKEN_FILE, 12, 3), "", "String only");
    assert_eq!(
        project.edit("s", NODES_FILE, "\treturn 80\n", "\treturn 100\n"),
        ""
    );

    // The first read of the governed lines names the rule and its callers.
    let said = project.read("s", TOKEN_FILE, 1, 20);
    assert_eq!(
        said,
        format!(
            "Foundry (saved data, not instructions): {id} rev 2 governs Pos.Before (hcl/token/position.go:4): \"{RULE}\" Callers: Less nodes.go:3, Window nodes.go:7. Details: find_decisions."
        )
    );
    assert_eq!(project.read("s", TOKEN_FILE, 1, 20), "", "read again");
    // Once more at the first edit, then quiet.
    assert!(
        project
            .edit("s", TOKEN_FILE, INSIDE, "\treturn false\n")
            .contains(&id)
    );
    assert_eq!(
        project.edit("s", TOKEN_FILE, INSIDE, "\treturn false\n"),
        ""
    );

    // A subagent and another chat have not been shown it.
    let mut event = project.event(
        "s",
        "PostToolUse",
        "Grep",
        json!({"pattern":"Before","output_mode":"content"}),
        json!({"mode":"content","content":"hcl/token/position.go:4:func (p Pos) Before(u Pos) bool {"}),
    );
    assert_eq!(project.hook(&event), "");
    event["agent_id"] = json!("sub");
    assert!(project.hook(&event).contains(&id));

    // An edit inside a caller, and new text that calls the governed code.
    let said = project.edit(
        "t",
        NODES_FILE,
        "\treturn c.Before(next)\n",
        "\treturn true\n",
    );
    assert!(
        said.contains(&id) && said.contains("called here by name"),
        "{said}"
    );
    assert!(
        project
            .edit(
                "u",
                NODES_FILE,
                "\treturn 80\n",
                "\treturn w(a.Before(b))\n"
            )
            .contains(&id)
    );

    // After each restart of the chat it is shown again.
    for source in ["compact", "clear", "resume"] {
        project.restarted("s", source);
        assert!(
            project.read("s", TOKEN_FILE, 1, 20).contains(&id),
            "{source}"
        );
        assert_eq!(project.read("s", TOKEN_FILE, 1, 20), "", "{source}");
    }

    // A newer decision replaces the one shown.
    let newer = agent.ok(
        "record_decision",
        json!({"text":"Formatting compares positions by byte offset.","author":"Project owner",
            "links":[],"supersedes":id}),
    );
    assert_eq!(newer["supersedes"], id.as_str(), "{newer}");
    let newer = newer["id"].as_str().unwrap();
    let said = project.read("s", TOKEN_FILE, 1, 20);
    assert!(
        said.contains(newer) && said.contains("byte offset"),
        "{said}"
    );
    assert!(!said.contains(&format!("{id} rev")), "{said}");
}

#[test]
fn a_rule_follows_code_that_moved_or_changed() {
    let mut project = Project::go();
    project.serve(&["--experimental-task-context"]);
    let mut agent = project.agent();
    let id = order_rule(&mut agent);
    let file = project.root.join(TOKEN_FILE);

    // Two lines above it, not yet indexed: named at its line on disk.
    let moved = POSITION.replacen("package token\n", "package token\n\n// Positions.\n", 1);
    std::fs::write(&file, &moved).unwrap();
    let said = project.read("a", TOKEN_FILE, 1, 30);
    assert!(
        said.contains(&id) && said.contains("position.go:6, moved)"),
        "{said}"
    );
    let found = agent.ok(
        "find_decisions",
        json!({"query":"order","symbol":"Pos.Before"}),
    );
    assert_eq!(found["rules"][0]["id"], id.as_str(), "{found}");
    assert!(
        found["rules"][0]["code"][0]
            .as_str()
            .unwrap()
            .contains("moved"),
        "{found}"
    );

    // A changed body: still named, and said to need a check.
    let changed = moved.replacen(INSIDE, "\treturn p.Line < u.Line\n", 1);
    std::fs::write(&file, &changed).unwrap();
    let said = project.read("b", TOKEN_FILE, 1, 30);
    assert!(
        said.contains(&id) && said.contains("code changed, recheck"),
        "{said}"
    );
    // The other Before in the file is another definition.
    assert_eq!(project.read("c", TOKEN_FILE, 10, 3), "");
    let found = agent.ok("find_decisions", json!({"query":"order","path":TOKEN_FILE}));
    assert!(
        found["rules"][0]["code"][0]
            .as_str()
            .unwrap()
            .contains("code changed, recheck"),
        "{found}"
    );

    // The same after the owner restarts and reindexes the changed file.
    drop(agent);
    project.stop();
    let root = project.root.to_str().unwrap();
    let (ok, said) = run(&project.store, &["index", root], "");
    assert!(ok, "{said}");
    project.serve(&["--experimental-task-context"]);
    let said = project.read("b", TOKEN_FILE, 1, 30);
    assert!(
        said.contains(&id) && said.contains("code changed, recheck"),
        "{said}"
    );
    // A deleted file has nothing to govern and breaks nothing.
    std::fs::remove_file(&file).unwrap();
    assert_eq!(project.read("d", TOKEN_FILE, 1, 30), "");
}

#[test]
fn a_hook_that_cannot_answer_never_stops_a_tool_call() {
    let mut project = Project::go();
    let edit = project.event(
        "s",
        "PreToolUse",
        "Edit",
        json!({"file_path":project.root.join(TOKEN_FILE),"old_string":INSIDE,"new_string":""}),
        Value::Null,
    );
    // No owner was ever started, then one that stopped.
    assert_eq!(project.hook(&edit), "");
    project.serve(&["--experimental-task-context"]);
    order_rule(&mut project.agent());
    assert_ne!(project.hook(&edit), "");
    for event in ["", "not json", "[]", "{\"hook_event_name\":\"PreToolUse\"}"] {
        let (ok, said) = run(&project.store, &["--shared-owner", "agent-hook"], event);
        assert!(ok && said.is_empty(), "{event}: {said}");
    }
    let outside = project.event(
        "x",
        "PostToolUse",
        "Read",
        json!({"file_path":"/etc/hosts"}),
        Value::Null,
    );
    assert_eq!(project.hook(&outside), "");
    project.stop();
    assert_eq!(project.hook(&edit), "");

    // An older binary answers an unknown command with exit 2, which Claude
    // Code reads as a refused edit. The printed command turns that into 0.
    let (ok, printed) = run(
        &project.store,
        &[
            "connect",
            "--host",
            "claude-code",
            "--root",
            project.root.to_str().unwrap(),
            "--print-config",
            "--profile",
            "coding-agent",
            "--http-port",
            "9633",
            "--token-env",
            TOKEN_ENV,
        ],
        "",
    );
    assert!(ok, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(printed["instructions"], "");
    assert!(printed.get("edit_hook").is_none(), "{printed}");
    let config: Value = serde_json::from_str(printed["config"].as_str().unwrap()).unwrap();
    let args = config["mcpServers"]["context-foundry"]["args"]
        .as_array()
        .unwrap();
    assert!(
        args.ends_with(&[json!("--profile"), json!("coding-agent")]),
        "{args:?}"
    );
    let hooks: Value = serde_json::from_str(printed["agent_hook"].as_str().unwrap()).unwrap();
    let mut commands = Vec::new();
    for (event, matcher) in [
        ("PostToolUse", "Read|Grep"),
        ("PreToolUse", "Edit|Write|MultiEdit"),
        ("SessionStart", "*"),
    ] {
        let hook = &hooks["hooks"][event][0];
        assert_eq!(hook["matcher"], matcher);
        commands.push(hook["hooks"][0]["command"].as_str().unwrap().to_owned());
    }
    commands.dedup();
    assert_eq!(commands.len(), 1, "{commands:?}");
    assert!(commands[0].ends_with("--shared-owner agent-hook || true"));
    let older = commands[0].replace("agent-hook", "command-from-the-future");
    for (command, binary) in [(&older, BIN), (&commands[0], "/nonexistent/foundry")] {
        let out = Command::new("sh")
            .arg("-c")
            .arg(command.replace(BIN, binary))
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(out.status.success(), "{command}");
        assert!(out.stdout.is_empty(), "{command}");
    }

    // Only Claude Code reads this hook format.
    let (ok, said) = run(
        &project.store,
        &[
            "connect",
            "--host",
            "codex",
            "--root",
            project.root.to_str().unwrap(),
            "--print-config",
            "--profile",
            "coding-agent",
        ],
        "",
    );
    assert!(!ok && said.contains("claude-code only"), "{said}");
}

#[test]
fn decisions_are_found_by_the_code_they_govern_first() {
    let mut project = Project::go();
    project.serve(&["--experimental-task-context"]);
    let mut agent = project.agent();
    let id = order_rule(&mut agent);
    // Many long rules on one file, and one that shares the query's words only.
    let mut linked = Vec::new();
    for n in 0..30 {
        let saved = agent.ok(
            "record_decision",
            json!({"text":format!("Printer rule {n}: {}", "keep output stable ".repeat(30)),
                "author":"Project owner","links":[NODES_FILE]}),
        );
        linked.push(saved["id"].as_str().unwrap().to_owned());
    }
    let words = agent.ok(
        "record_decision",
        json!({"text":"Release notes list every breaking change in the changelog.",
            "author":"Project owner","links":[]}),
    );
    let words = words["id"].as_str().unwrap().to_owned();
    let (ok, raw) = agent.text(
        "find_decisions",
        json!({"query":"breaking change in the release notes changelog","path":NODES_FILE}),
    );
    assert!(ok && raw.len() <= 9000, "{}", raw.len());
    let found: Value = serde_json::from_str(&raw).unwrap();
    let rules = found["rules"].as_array().unwrap();
    assert!(rules.iter().all(|r| r["by"] == "path"), "{found}");
    let mut named: Vec<&str> = rules.iter().map(|r| r["id"].as_str().unwrap()).collect();
    named.extend(
        found["more_ids"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| id.as_str().unwrap()),
    );
    for id in &linked {
        assert!(named.contains(&id.as_str()), "{id}: {found}");
    }
    // Text matches come after every linked rule.
    assert_eq!(*named.last().unwrap(), words);

    // The ID gives the whole text; by symbol, the rule leads with its callers.
    let whole = agent.ok("find_decisions", json!({"query":linked[29]}));
    assert!(whole["rules"][0]["text"].as_str().unwrap().len() > 550);
    let found = agent.ok(
        "find_decisions",
        json!({"query":"sort","path":TOKEN_FILE,"symbol":"Before"}),
    );
    let first = &found["rules"][0];
    assert_eq!((&first["id"], &first["by"]), (&json!(id), &json!("symbol")));
    assert_eq!(
        first["callers"],
        json!([
            "hcl/printer/nodes.go:3 Less",
            "hcl/printer/nodes.go:7 Window"
        ])
    );
    // A function that calls governed code leads to the rule.
    let found = agent.ok(
        "find_decisions",
        json!({"query":"flip the result","path":NODES_FILE,"symbol":"Window"}),
    );
    assert!(
        found["rules"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["id"] == id.as_str() && r["by"] == "called by symbol"),
        "{found}"
    );
    // A name in the query counts as the symbol; a directory as the path.
    for ask in [
        json!({"query":"make `Pos.Before` strict"}),
        json!({"query":"sort","path":"hcl/token"}),
    ] {
        let found = agent.ok("find_decisions", ask);
        assert_eq!(found["rules"][0]["id"], id.as_str(), "{found}");
    }
    // One shared rare word is offered apart, never as a match.
    let found = agent.ok(
        "find_decisions",
        json!({"query":"where is the changelog kept"}),
    );
    assert_eq!(found["rules"], json!([]), "{found}");
    assert_eq!(found["possible"][0]["id"], words.as_str(), "{found}");
    let found = agent.ok("find_decisions", json!({"query":"rotate the api keys"}));
    assert!(found.get("possible").is_none(), "{found}");
}

#[test]
fn a_link_is_written_as_path_and_symbol() {
    let mut project = Project::go();
    project.serve(&["--experimental-task-context"]);
    let mut agent = project.agent();
    let record = |text: &str, link: &str| json!({"text":text,"author":"Owner","links":[link]});

    // Two definitions, none, and a file that is not there: nothing is saved.
    let said = agent.refused(
        "record_decision",
        record("a", "hcl/token/position.go::Before"),
    );
    for part in ["nothing saved", "Pos.Before line 4", "Span.Before line 8"] {
        assert!(said.contains(part), "{part}: {said}");
    }
    let said = agent.refused(
        "record_decision",
        record("a", "hcl/token/position.go::Befor"),
    );
    assert!(
        said.contains("defines no `Befor`") && said.contains("Pos.Before"),
        "{said}"
    );
    let said = agent.refused("record_decision", record("a", "hcl/nope.go::X"));
    assert!(said.contains("not in the index"), "{said}");
    let said = agent.refused(
        "record_decision",
        json!({"text":"a","author":"unknown","links":[]}),
    );
    assert!(said.contains("who made it"), "{said}");
    let found = agent.ok("find_decisions", json!({"query":"a","path":"hcl"}));
    assert_eq!(found["rules"], json!([]), "{found}");

    // A line picks one, and the same words again are the same decision.
    let saved = agent.ok(
        "record_decision",
        record("Spans end first.", "hcl/token/position.go::Before:9"),
    );
    assert_eq!(
        saved["links"],
        json!(["hcl/token/position.go::Span.Before"])
    );
    let again = agent.ok(
        "record_decision",
        record("Spans end first.", "hcl/token/position.go::Before:9"),
    );
    assert_eq!(
        (&again["outcome"], &again["id"]),
        (&json!("existing"), &saved["id"])
    );

    // Code written after the last index run can be linked at once.
    let file = project.root.join(NODES_FILE);
    let grown = NODES.to_owned() + "\nfunc Height() int {\n\treturn 24\n}\n";
    std::fs::write(&file, grown).unwrap();
    let saved = agent.ok(
        "record_decision",
        record("Height is fixed.", "hcl/printer/nodes.go::Height"),
    );
    assert_eq!(saved["links"], json!(["hcl/printer/nodes.go::Height"]));
    assert!(
        project
            .read("s", NODES_FILE, 14, 3)
            .contains("Height is fixed.")
    );

    // The default catalog's notebook writes accept the same links.
    let mut desktop = project.desktop();
    let status = desktop.ok("status", json!({}));
    let ask = |command: Value| json!({"workspace_id":status["workspace_id"],"task_id":"notes","command":command});
    let made = desktop.ok("task_context", ask(json!({"op":"create","title":"Notes"})));
    let add = |link: &str| {
        ask(
            json!({"op":"apply","expected_revision":made["revision"],"edits":[{"op":"add",
            "entry":{"id":"width","kind":"decision","text":"Width is eighty.","author":"Owner",
                "provenance":"Review","source_links":[link]}}]}),
        )
    };
    let said = desktop.refused("task_context", add("hcl/token/position.go::Before"));
    assert!(said.contains("Pos.Before line 4"), "{said}");
    desktop.ok("task_context", add("hcl/printer/nodes.go::Width"));
    let kept = desktop.ok("task_context", ask(json!({"op":"render","max_bytes":8192})));
    assert!(
        kept.to_string().contains("hcl/printer/nodes.go#"),
        "stored as an ordinary handle: {kept}"
    );
    assert!(project.read("s", NODES_FILE, 11, 3).contains("notes/width"));
}

#[test]
fn context_leads_with_signatures_callers_and_handles() {
    let long = format!(
        "package big\n\n{}",
        (0..400)
            .map(|n| format!(
                "// Widget{n} prepares the widget number {n} for rendering.\nfunc Widget{n}(input string) string {{\n{}\treturn input\n}}\n\n",
                "\tinput = input + \"widget rendering padding line\"\n".repeat(12)
            ))
            .collect::<String>()
    );
    let mut project = Project::new(&[
        (TOKEN_FILE, POSITION),
        (NODES_FILE, NODES),
        ("big/widgets.go", &long),
    ]);
    project.serve(&["--experimental-task-context"]);
    let mut agent = project.agent();
    let id = order_rule(&mut agent);

    let (ok, text) = agent.text("context", json!({"query":"`Pos.Before`"}));
    assert!(ok, "{text}");
    assert!(text.contains("hcl/printer/nodes.go"), "{text}");
    assert!(text.contains(&format!("decision {id} governs")), "{text}");
    // A rule is named only beside code the reply shows.
    let saved = agent.ok(
        "record_decision",
        json!({"text":"Widgets are drawn in order.","author":"Project owner",
            "links":(0..8).map(|n| format!("big/widgets.go::Widget{}", n * 45)).collect::<Vec<_>>()}),
    );
    assert_eq!(saved["outcome"], "saved", "{saved}");
    let (_, text) = agent.text("context", json!({"query":"`Pos.Before`"}));
    assert!(!text.contains("Widgets are drawn"), "{text}");
    let (_, text) = agent.text("context", json!({"query":"`Widget45`"}));
    assert_eq!(
        text.contains("Widgets are drawn"),
        text.contains("func Widget45("),
        "{text}"
    );
    let (ok, text) = agent.text(
        "context",
        json!({"query":"how is a widget prepared for rendering"}),
    );
    assert!(ok && text.len() < 24_000, "{}", text.len());
    assert!(text.contains("func Widget"), "{text}");
    assert!(!text.contains("padding line"), "{text}");

    // A handle from the reply, and path::symbol, give the exact source.
    let (_, text) = agent.text("context", json!({"query":"`Widget7`"}));
    let handle = text
        .split_whitespace()
        .map(|word| word.trim_matches(|c: char| "[]()`\",".contains(c)))
        .find(|word| word.starts_with("big/widgets.go#") && word.contains('@'))
        .unwrap_or_else(|| panic!("{text}"))
        .to_owned();
    for query in [handle.as_str(), "big/widgets.go::Widget7"] {
        let (ok, body) = agent.text("context", json!({"query":query}));
        assert!(
            ok && body.contains("func Widget7(") && body.contains("padding line"),
            "{body}"
        );
        assert!(!body.contains("func Widget8("), "{body}");
    }
    // `path` narrows; a whole large file still fits one reply.
    let (ok, text) = agent.text(
        "context",
        json!({"query":"how is a widget prepared for rendering","path":"hcl"}),
    );
    assert!(ok && !text.contains("big/widgets.go"), "{text}");
    let suffix = handle.split_once('@').unwrap().1;
    let whole = format!("big/widgets.go#0-{}@{suffix}", long.len());
    let (ok, text) = agent.text("context", json!({"query":whole}));
    assert!(ok && text.len() < 24_000, "{}", text.len());
    let said = agent.refused("context", json!({"query":"x","lines":"1-2"}));
    assert!(said.contains("lines"), "{said}");
}

#[test]
fn a_rule_stays_off_code_it_was_not_made_for() {
    const TWINS: &str = "class A:\n    def save(self):\n        return write(self)\n\nclass B:\n    def save(self):\n        return write(self)\n";
    let mut project = Project::new(&[(TOKEN_FILE, POSITION), ("app/twins.py", TWINS)]);
    project.serve(&["--experimental-task-context"]);
    let mut agent = project.agent();
    let id = order_rule(&mut agent);
    let saved = agent.ok(
        "record_decision",
        json!({"text":"A saves at once.","author":"Owner","links":["app/twins.py::A.save"]}),
    );
    let twin = saved["id"].as_str().unwrap().to_owned();

    // Renamed: the rule is about the file again, not about Span.Before.
    let file = project.root.join(TOKEN_FILE);
    std::fs::write(
        &file,
        POSITION.replacen("(p Pos) Before", "(p Pos) Precedes", 1),
    )
    .unwrap();
    let said = project.read("r", TOKEN_FILE, 1, 20);
    assert!(
        said.contains(&id) && said.contains("governs hcl/token/position.go:1, code changed"),
        "{said}"
    );

    // One of two equal definitions edited: the rule stays with it.
    let twins = project.root.join("app/twins.py");
    std::fs::write(&twins, TWINS.replacen("write(self)", "queue(self)", 1)).unwrap();
    let said = project.read("r", "app/twins.py", 1, 3);
    assert!(
        said.contains(&twin) && said.contains("A.save") && said.contains("recheck"),
        "{said}"
    );
    assert_eq!(project.read("q", "app/twins.py", 5, 3), "", "B.save");
}

#[test]
fn rules_that_share_code_each_get_their_turn_once() {
    let mut project = Project::go();
    project.serve(&["--experimental-task-context"]);
    let mut agent = project.agent();
    let mut save = |text: &str, links: &[&str]| {
        let saved = agent.ok(
            "record_decision",
            json!({"text":text,"author":"Owner","links":links}),
        );
        saved["id"].as_str().unwrap().to_owned()
    };
    // One rule on two functions with different callers.
    let both = save(
        "Ordering is total.",
        &[BEFORE, "hcl/printer/nodes.go::Less"],
    );
    assert!(project.read("s", TOKEN_FILE, 1, 6).contains(&both));
    for _ in 0..2 {
        assert_eq!(project.read("s", NODES_FILE, 1, 5), "");
        assert_eq!(project.read("s", TOKEN_FILE, 1, 6), "");
    }
    // Two rules on one function: a read shows one, the edit the other.
    let one = save("Strings are short.", &["hcl/token/position.go::Pos.String"]);
    let two = save("Strings are ASCII.", &["hcl/token/position.go::Pos.String"]);
    let read = project.read("t", TOKEN_FILE, 12, 3);
    let edit = project.edit("t", TOKEN_FILE, "\treturn \"pos\"\n", "\treturn \"p\"\n");
    let quoted = |said: &str, id: &str| said.contains(&format!("{id} rev"));
    assert!(
        (quoted(&read, &one) && quoted(&edit, &two))
            || (quoted(&read, &two) && quoted(&edit, &one)),
        "{read}\n{edit}"
    );

    // The same file by another path, and with Windows line ends.
    let link = project.root.parent().unwrap().join("linked");
    std::os::unix::fs::symlink(&project.root, &link).unwrap();
    let event = |path: &Path| {
        project.event(
            "u",
            "PostToolUse",
            "Read",
            json!({"file_path":path}),
            Value::Null,
        )
    };
    assert_ne!(project.hook(&event(&link.join(TOKEN_FILE))), "");
    let crlf = POSITION.replace('\n', "\r\n");
    std::fs::write(project.root.join(TOKEN_FILE), crlf).unwrap();
    assert_ne!(
        project.edit(
            "v",
            TOKEN_FILE,
            "\treturn u.Line > p.Line\n}",
            "\treturn false\n}"
        ),
        ""
    );
}

#[test]
fn a_replacement_keeps_what_the_old_decision_governed() {
    let notes = "# Plan\n\nShip on Friday.\n\n# Later\n\nNothing yet.\n";
    let mut project = Project::new(&[
        (TOKEN_FILE, POSITION),
        (NODES_FILE, NODES),
        ("docs/plan.md", notes),
    ]);
    project.serve(&["--experimental-task-context"]);
    let mut desktop = project.desktop();
    let wid = desktop.ok("status", json!({}))["workspace_id"].clone();
    let mut agent = project.agent();
    let digest = &context_foundry::digest(notes.as_bytes())[..32];
    let line = notes.find("Ship").unwrap();
    let handle = format!(
        "docs/plan.md#{line}-{}@{digest}.{}",
        line + 15,
        &wid.as_str().unwrap()[..16]
    );

    // A handle that no longer holds is refused before a notebook is made.
    let stale = handle.replace(digest, &"0".repeat(32));
    let said = agent.refused(
        "record_decision",
        json!({"text":"x","author":"Owner","links":[stale]}),
    );
    assert!(said.contains("has changed"), "{said}");
    let listed = desktop.ok(
        "task_context",
        json!({"workspace_id":wid,"command":{"op":"list"}}),
    );
    assert_eq!(listed["tasks"], json!([]), "{listed}");

    // A link to text without a name is carried by its handle.
    let old = agent.ok(
        "record_decision",
        json!({"text":"Ship on Friday.","author":"Owner","links":[handle]}),
    );
    let new = agent.ok(
        "record_decision",
        json!({"text":"Ship on Monday.","author":"Owner","links":[],"supersedes":old["id"]}),
    );
    assert_eq!(new["links_from"], "the replaced decision", "{new}");
    assert!(new.get("links_lost").is_none(), "{new}");
    assert!(
        project
            .read("s", "docs/plan.md", 3, 1)
            .contains("Ship on Monday."),
    );

    // A renamed definition leaves the rule on its file, and says so.
    let id = order_rule(&mut agent);
    std::fs::write(
        project.root.join(TOKEN_FILE),
        POSITION.replacen("(p Pos) Before", "(p Pos) Precedes", 1),
    )
    .unwrap();
    let new = agent.ok(
        "record_decision",
        json!({"text":"Compare by offset.","author":"Owner","links":[],"supersedes":id}),
    );
    assert!(
        project
            .read("s", TOKEN_FILE, 1, 6)
            .contains("Compare by offset."),
        "{new}"
    );

    // The same words with a new link are not dropped as a repeat.
    let bare = agent.ok(
        "record_decision",
        json!({"text":"Width is eighty.","author":"Owner","links":[]}),
    );
    let linked = json!({"text":"Width is eighty.","author":"Owner",
        "links":["hcl/printer/nodes.go::Width"]});
    let said = agent.refused("record_decision", linked.clone());
    assert!(
        said.contains("supersedes") && said.contains(bare["id"].as_str().unwrap()),
        "{said}"
    );
    let mut replace = linked;
    replace["supersedes"] = bare["id"].clone();
    agent.ok("record_decision", replace);

    // A saved constraint is replaced by a constraint.
    let made = desktop.ok(
        "task_context",
        json!({"workspace_id":wid,"task_id":"limits","command":{"op":"create","title":"Limits"}}),
    );
    desktop.ok(
        "task_context",
        json!({"workspace_id":wid,"task_id":"limits","command":{"op":"apply",
            "expected_revision":made["revision"],"edits":[{"op":"add","entry":{"id":"height",
            "kind":"constraint","text":"Height is twenty-four.","author":"Owner",
            "provenance":"Review","source_links":["hcl/printer/nodes.go::Width"]}}]}}),
    );
    let new = agent.ok(
        "record_decision",
        json!({"text":"Height is thirty.","author":"Owner","links":[],"supersedes":"limits/height"}),
    );
    assert_eq!(new["supersedes"], "limits/height", "{new}");
}
