//! `labcanvas-cli`: LabCanvas without the window. It runs the same registered commands as the
//! app's panels, exports PNGs, and serves them to agents over MCP (`labcanvas-cli mcp`).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use craft_jsonrpc::{Handler, Request, RpcError};
use craft_mcp::roots::{Access, Roots};
use labcanvas::commands::{self, Command};
use labcanvas::export::{self, ExportFont};
use labcanvas::library::{self, IconStore};
use labcanvas::model::{self, Doc};
use labcanvas::theme;
use serde_json::{json, Value};

/// The largest project file read, so a hostile file can't exhaust memory.
const MAX_PROJECT_BYTES: u64 = 32 * 1024 * 1024;
/// The largest export scale.
const MAX_SCALE: f32 = 4.0;

const USAGE: &str = "\
LabCanvas command line

Usage:
  labcanvas-cli commands
      List the registered commands.
  labcanvas-cli icons [SEARCH]
      List icon keys, titles, categories and licences.
  labcanvas-cli templates
      List the built-in templates and their indexes.
  labcanvas-cli run [PROJECT] --commands FILE [--out PATH]
      Apply a JSON array of commands to PROJECT (or to an empty page) and save the result to
      --out, or back to PROJECT. Prints the id of each item a command created.
  labcanvas-cli export PROJECT OUT.png [--scale N]
      Render PROJECT to a PNG at scale N (1 to 4, default 1).
  labcanvas-cli mcp --automation-read-root DIR --automation-write-root DIR
      Serve the commands to an agent over MCP on stdin and stdout. Both roots are required and
      may be repeated; files outside them are refused.

A command is JSON tagged by \"command\", for example:
  {\"command\": \"update_item\", \"id\": 3, \"set\": {\"cx\": 400, \"opacity\": 0.5}}
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("commands") => {
            print_commands();
            Ok(())
        }
        Some("icons") => {
            print_icons(args.get(1).map(String::as_str).unwrap_or(""));
            Ok(())
        }
        Some("templates") => {
            print_templates();
            Ok(())
        }
        Some("run") => run(&args[1..]),
        Some("export") => export_cmd(&args[1..]),
        Some("mcp") => mcp(&args[1..]),
        Some("-h" | "--help" | "help") | None => {
            print!("{USAGE}");
            Ok(())
        }
        Some(other) => Err(format!("unknown command `{other}`\n\n{USAGE}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("labcanvas-cli: {e}");
            ExitCode::FAILURE
        }
    }
}

fn print_commands() {
    for (name, what) in commands::REGISTRY {
        println!("{name}\t{what}");
    }
}

fn icon_rows(query: &str) -> Vec<Value> {
    library::filtered(labcanvas::icon_data::ICONS, None, query)
        .into_iter()
        .map(|d| {
            json!({"key": d.key, "title": d.title, "category": d.category,
                   "author": d.author, "license": d.license, "source": d.source})
        })
        .collect()
}

fn print_icons(query: &str) {
    for d in library::filtered(labcanvas::icon_data::ICONS, None, query) {
        println!("{}\t{}\t{}\t{}", d.key, d.title, d.category, d.license);
    }
}

fn template_rows() -> Vec<Value> {
    model::template_infos()
        .iter()
        .enumerate()
        .map(|(i, (name, desc))| json!({"index": i, "name": name, "description": desc}))
        .collect()
}

fn print_templates() {
    for (i, (name, desc)) in model::template_infos().iter().enumerate() {
        println!("{i}\t{name}\t{desc}");
    }
}

/// Every value of `--name value` or `--name=value`, removed from `rest`.
fn take_all(rest: &mut Vec<String>, name: &str) -> Result<Vec<String>, String> {
    let prefix = format!("{name}=");
    let mut values = Vec::new();
    let mut kept = Vec::new();
    let mut args = std::mem::take(rest).into_iter();
    while let Some(arg) = args.next() {
        if arg == name {
            values.push(args.next().ok_or_else(|| format!("{name} needs a value"))?);
        } else if let Some(v) = arg.strip_prefix(&prefix) {
            values.push(v.to_string());
        } else {
            kept.push(arg);
        }
    }
    *rest = kept;
    Ok(values)
}

/// The value of a flag that may be given once.
fn take_flag(rest: &mut Vec<String>, name: &str) -> Result<Option<String>, String> {
    let mut values = take_all(rest, name)?;
    if values.len() > 1 {
        return Err(format!("{name} was given more than once"));
    }
    Ok(values.pop())
}

fn no_extra(rest: &[String]) -> Result<(), String> {
    match rest.first() {
        Some(a) => Err(format!("unexpected argument `{a}`")),
        None => Ok(()),
    }
}

fn read_figure(path: &Path) -> Result<Doc, String> {
    let size = std::fs::metadata(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .len();
    if size > MAX_PROJECT_BYTES {
        return Err(format!(
            "{} is {size} bytes, more than the {MAX_PROJECT_BYTES} a project may be",
            path.display()
        ));
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Doc::from_json(&text).map_err(|e| format!("{} is not a LabCanvas project: {e}", path.display()))
}

fn write_figure(doc: &Doc, path: &Path) -> Result<(), String> {
    std::fs::write(path, doc.to_json()).map_err(|e| format!("{}: {e}", path.display()))
}

/// Run commands in order. Stops at the first that fails, naming it; the figure then holds the
/// commands before it, and the caller does not save it.
fn apply_all(doc: &mut Doc, cmds: &[Command]) -> Result<Vec<Option<u64>>, String> {
    cmds.iter()
        .enumerate()
        .map(|(i, cmd)| {
            commands::apply(doc, cmd)
                .map(|a| a.created)
                .map_err(|e| format!("command {} failed: {e}", i + 1))
        })
        .collect()
}

fn parse_commands(value: Value) -> Result<Vec<Command>, String> {
    serde_json::from_value(value).map_err(|e| format!("commands: {e}"))
}

fn run(args: &[String]) -> Result<(), String> {
    let mut rest = args.to_vec();
    let file = take_flag(&mut rest, "--commands")?.ok_or("run needs --commands FILE")?;
    let out = take_flag(&mut rest, "--out")?;
    let project = (!rest.is_empty()).then(|| rest.remove(0));
    no_extra(&rest)?;
    let target = out
        .or_else(|| project.clone())
        .ok_or("run without a PROJECT needs --out PATH")?;
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{file}: {e}"))?;
    let value: Value = serde_json::from_str(&text).map_err(|e| format!("{file}: {e}"))?;
    let cmds = parse_commands(value)?;
    let mut doc = match &project {
        Some(p) => read_figure(Path::new(p))?,
        None => Doc::blank(),
    };
    let created = apply_all(&mut doc, &cmds)?;
    write_figure(&doc, Path::new(&target))?;
    for (i, id) in created.iter().enumerate() {
        if let Some(id) = id {
            println!("command {}: created item {id}", i + 1);
        }
    }
    println!("saved {target}");
    Ok(())
}

fn render(doc: &Doc, out: &Path, scale: f32) -> Result<(u32, u32), String> {
    if !(1.0..=MAX_SCALE).contains(&scale) {
        return Err(format!("scale must be from 1 to {MAX_SCALE}"));
    }
    let mut icons = IconStore::new(theme::ui_font().to_vec());
    let font = ExportFont::new(theme::ui_font())?;
    let size = export::export_png(doc, scale, out, &mut icons, &font)?;
    if let Some(bad) = icons.failures().first() {
        return Err(format!("an icon could not be drawn: {bad}"));
    }
    Ok(size)
}

fn export_cmd(args: &[String]) -> Result<(), String> {
    let mut rest = args.to_vec();
    let scale = match take_flag(&mut rest, "--scale")? {
        Some(s) => s
            .parse::<f32>()
            .map_err(|_| format!("--scale `{s}` is not a number"))?,
        None => 1.0,
    };
    if rest.len() != 2 {
        return Err("export needs PROJECT and OUT.png".into());
    }
    let doc = read_figure(Path::new(&rest[0]))?;
    let (w, h) = render(&doc, Path::new(&rest[1]), scale)?;
    println!("exported {w} × {h} PNG to {}", rest[1]);
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// MCP

fn mcp(args: &[String]) -> Result<(), String> {
    let mut rest = args.to_vec();
    let read: Vec<PathBuf> = take_all(&mut rest, "--automation-read-root")?
        .into_iter()
        .map(PathBuf::from)
        .collect();
    let write: Vec<PathBuf> = take_all(&mut rest, "--automation-write-root")?
        .into_iter()
        .map(PathBuf::from)
        .collect();
    no_extra(&rest)?;
    // House rule 18: no roots, no server.
    let roots = Roots::required(&read, &write).map_err(|e| {
        format!("{e}; `mcp` needs --automation-read-root DIR and --automation-write-root DIR")
    })?;
    eprintln!("labcanvas-cli mcp: files confined to {}", roots.describe());

    let session = craft_mcp::Session::new(
        "labcanvas",
        env!("CARGO_PKG_VERSION"),
        craft_mcp::Policy::Compatible,
    )
    .with_versions(&craft_mcp::SUPPORTED_PROTOCOL_VERSIONS)
    .map_err(|e| e.message)?;
    let mut server = Server {
        session,
        roots,
        in_batch: false,
    };
    let limits = craft_mcp::jsonrpc_limits();
    let stdin = std::io::stdin();
    let mut input = stdin.lock();
    let stdout = std::io::stdout();
    loop {
        let line = match craft_jsonrpc::read_line(&mut input, limits.max_message_bytes) {
            Ok(Some(line)) => line,
            Ok(None) => return Ok(()),
            Err(craft_jsonrpc::LineError::TooLong) => {
                reply(
                    &stdout,
                    &craft_jsonrpc::ParseError::MessageTooLarge.error_response(),
                )?;
                continue;
            }
            Err(e) => return Err(e.to_string()),
        };
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        let answer = match craft_jsonrpc::parse_json(&line, limits) {
            Ok(value) => {
                server.in_batch = value.is_array();
                if server.in_batch && !server.session.accepts_batches() {
                    Some(craft_jsonrpc::error_response(
                        Value::Null,
                        RpcError::new(-32600, "Invalid Request"),
                    ))
                } else {
                    craft_jsonrpc::process_with(&value, limits, &mut server)
                        .unwrap_or_else(|e| Some(e.error_response()))
                }
            }
            Err(e) => Some(e.error_response()),
        };
        if let Some(answer) = answer {
            reply(&stdout, &answer)?;
        }
    }
}

fn reply(stdout: &std::io::Stdout, value: &Value) -> Result<(), String> {
    let mut out = stdout.lock();
    writeln!(out, "{value}")
        .and_then(|()| out.flush())
        .map_err(|e| e.to_string())
}

struct Server {
    session: craft_mcp::Session,
    roots: Roots,
    in_batch: bool,
}

impl Handler for Server {
    fn request(&mut self, request: Request<'_>) -> Result<Value, RpcError> {
        if let Some(answer) = self.session.request(request, self.in_batch) {
            return answer;
        }
        match request.method {
            "tools/list" => Ok(craft_mcp::tool_list(tools())),
            "tools/call" => {
                let params = request.params.cloned().unwrap_or_else(|| json!({}));
                let (name, arguments) = craft_mcp::tool_call(&params)?;
                Ok(match self.call(name, &arguments) {
                    Ok(text) => craft_mcp::text_tool_result(&text, false),
                    Err(e) => craft_mcp::text_tool_result(&e, true),
                })
            }
            _ => Err(RpcError::new(-32601, "Method not found")),
        }
    }

    fn notification(&mut self, request: Request<'_>) {
        self.session.notification(request);
    }
}

fn tools() -> Value {
    let path = |what: &str| json!({"type": "string", "description": what});
    json!([
        {"name": "list_commands", "description": "The registered commands and what each does.",
         "inputSchema": {"type": "object", "properties": {}}},
        {"name": "list_icons", "description": "Icons in the library: key, title, category, author, licence and source. The key is what an icon item's `icon` field takes.",
         "inputSchema": {"type": "object", "properties": {"search": {"type": "string"}}}},
        {"name": "list_templates", "description": "The built-in templates and their indexes, for the load_template command.",
         "inputSchema": {"type": "object", "properties": {}}},
        {"name": "read_figure", "description": "A project file's figure as JSON: page settings and every item with its id.",
         "inputSchema": {"type": "object", "required": ["path"], "properties": {"path": path("Project file, inside a read root.")}}},
        {"name": "apply_commands", "description": "Apply commands in order to a project (or to an empty page when `path` is left out) and save the result. Nothing is saved if a command fails; the error names it.",
         "inputSchema": {"type": "object", "required": ["commands", "save_to"], "properties": {
             "path": path("Project to start from, inside a read root."),
             "commands": {"type": "array", "items": {"type": "object"}, "description": concat!(
                 "Commands tagged by \"command\"; list_commands names them all. ",
                 "Changes go in a nested `set` object, and a new item's `kind` is itself tagged by \"kind\". ",
                 "Example: [{\"command\":\"load_template\",\"index\":0}, ",
                 "{\"command\":\"set_figure\",\"set\":{\"title\":\"My figure\"}}, ",
                 "{\"command\":\"add_item\",\"item\":{\"kind\":{\"kind\":\"text\",\"text\":\"Label\",\"size\":20,\"color\":[22,33,58],\"align\":\"center\"},\"cx\":640,\"cy\":680,\"w\":200,\"h\":30}}, ",
                 "{\"command\":\"add_item\",\"item\":{\"kind\":{\"kind\":\"icon\",\"icon\":\"organelle_mitochondria\"},\"cx\":300,\"cy\":300,\"w\":160,\"h\":120}}, ",
                 "{\"command\":\"update_item\",\"id\":3,\"set\":{\"opacity\":0.5}}]. ",
                 "read_figure shows every field an item has.")},
             "save_to": path("Where to save the project, inside a write root.")}}},
        {"name": "export_png", "description": "Render a project to a PNG.",
         "inputSchema": {"type": "object", "required": ["path", "out"], "properties": {
             "path": path("Project file, inside a read root."),
             "out": path("PNG to write, inside a write root."),
             "scale": {"type": "number", "minimum": 1, "maximum": MAX_SCALE}}}}
    ])
}

impl Server {
    fn path(&self, args: &Value, key: &str, access: Access) -> Result<PathBuf, String> {
        let raw = args
            .get(key)
            .and_then(Value::as_str)
            .ok_or_else(|| format!("`{key}` must be a path"))?;
        self.roots
            .check(Path::new(raw), access)
            .map_err(|e| e.to_string())
    }

    fn call(&self, name: &str, args: &Value) -> Result<String, String> {
        match name {
            "list_commands" => {
                let rows: Vec<Value> = commands::REGISTRY
                    .iter()
                    .map(|(n, d)| json!({"command": n, "description": d}))
                    .collect();
                Ok(Value::Array(rows).to_string())
            }
            "list_icons" => {
                let q = args.get("search").and_then(Value::as_str).unwrap_or("");
                Ok(Value::Array(icon_rows(q)).to_string())
            }
            "list_templates" => Ok(Value::Array(template_rows()).to_string()),
            "read_figure" => {
                let path = self.path(args, "path", Access::Read)?;
                Ok(read_figure(&path)?.to_json())
            }
            "apply_commands" => {
                let mut doc = match args.get("path") {
                    Some(_) => read_figure(&self.path(args, "path", Access::Read)?)?,
                    None => Doc::blank(),
                };
                let save_to = self.path(args, "save_to", Access::Write)?;
                let cmds = parse_commands(args.get("commands").cloned().unwrap_or(Value::Null))?;
                let created = apply_all(&mut doc, &cmds)?;
                write_figure(&doc, &save_to)?;
                Ok(json!({"saved": save_to.display().to_string(), "created": created}).to_string())
            }
            "export_png" => {
                let doc = read_figure(&self.path(args, "path", Access::Read)?)?;
                let out = self.path(args, "out", Access::Write)?;
                let scale = args.get("scale").and_then(Value::as_f64).unwrap_or(1.0) as f32;
                let (w, h) = render(&doc, &out, scale)?;
                Ok(format!("exported {w} × {h} PNG to {}", out.display()))
            }
            other => Err(format!("no tool `{other}`")),
        }
    }
}
