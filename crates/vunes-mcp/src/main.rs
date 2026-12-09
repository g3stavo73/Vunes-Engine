//! Vunes Engine MCP server.
//!
//! Speaks newline-delimited JSON-RPC 2.0 over stdio and exposes project and
//! scene tools to compatible AI agents. Write tools require `confirm: true`.

mod project;
mod resources;
mod rpc;
mod tools;

use rpc::{Response, INVALID_PARAMS, METHOD_NOT_FOUND, PARSE_ERROR};
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
use vunes_core::VERSION;

const PROTOCOL_VERSION: &str = "2025-06-18";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--version" || arg == "-V") {
        println!("vunes-mcp {VERSION}");
        return;
    }
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("vunes-mcp {VERSION}\n\nMCP stdio server for Vunes Engine projects.");
        return;
    }
    if let Err(error) = serve() {
        eprintln!("vunes-mcp: {error}");
        std::process::exit(1);
    }
}

fn serve() -> io::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(response) = handle_line(&line) {
            serde_json::to_writer(&mut stdout, &response)?;
            stdout.write_all(b"\n")?;
            stdout.flush()?;
        }
    }
    Ok(())
}

fn handle_line(line: &str) -> Option<Response> {
    let request: rpc::Request = match serde_json::from_str(line) {
        Ok(request) => request,
        Err(error) => {
            return Some(Response::error(
                Value::Null,
                PARSE_ERROR,
                format!("invalid JSON: {error}"),
            ));
        }
    };
    let id = request.id.clone();
    if request.jsonrpc != "2.0" {
        return id.map(|id| Response::error(id, rpc::INVALID_REQUEST, "jsonrpc must be \"2.0\""));
    }
    let response = dispatch(&request);
    id.map(|id| match response {
        Ok(result) => Response::success(id, result),
        Err((code, message)) => Response::error(id, code, message),
    })
}

fn dispatch(request: &rpc::Request) -> Result<Value, (i32, String)> {
    match request.method.as_str() {
        "initialize" => {
            let requested = request
                .params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or(PROTOCOL_VERSION);
            Ok(json!({
                "protocolVersion": requested,
                "capabilities": { "tools": {}, "resources": {} },
                "serverInfo": { "name": "vunes-mcp", "version": VERSION },
                "instructions": "Vunes Engine project tools. Write tools require confirm=true."
            }))
        }
        "notifications/initialized" | "initialized" => Ok(Value::Null),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools::definitions() })),
        "tools/call" => {
            let name = request
                .params
                .get("name")
                .and_then(Value::as_str)
                .ok_or_else(|| (INVALID_PARAMS, "missing tool name".to_string()))?;
            let arguments = request
                .params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            match tools::call(name, &arguments) {
                Ok(text) => Ok(json!({
                    "content": [{ "type": "text", "text": text }],
                    "isError": false
                })),
                Err(error) => Ok(json!({
                    "content": [{ "type": "text", "text": error }],
                    "isError": true
                })),
            }
        }
        "resources/list" => Ok(resources::list()),
        "resources/read" => {
            let uri = request
                .params
                .get("uri")
                .and_then(Value::as_str)
                .ok_or_else(|| (INVALID_PARAMS, "missing resource uri".to_string()))?;
            resources::read(uri).map_err(|error| (INVALID_PARAMS, error))
        }
        "shutdown" => Ok(Value::Null),
        other => Err((METHOD_NOT_FOUND, format!("method not found: {other}"))),
    }
}
