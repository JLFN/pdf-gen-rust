/// PDF Gen Rust - MCP server for ISO-standard document generation.
/// Exposes 4 tools: tech_spec, ops_manual, iso25010_report, generate_all.
use std::io::{self, BufRead, Write};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

mod pdf;

// ── MCP Protocol ──────────────────────────────────────────────────

#[derive(Deserialize)]
struct RpcRequest {
    #[allow(dead_code)]
    jsonrpc: String,
    #[serde(default)]
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Option<Value>,
}

#[derive(Serialize)]
struct RpcResponse {
    jsonrpc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<RpcError>,
}

#[derive(Serialize)]
struct RpcError {
    code: i32,
    message: String,
}

const TOOLS: &[(&str, &str)] = &[
    ("generate_technical_specification", "Generate TECHNICAL_SPECIFICATION.pdf — architecture, API spec, security model"),
    ("generate_operations_manual", "Generate setup-operations-manual.pdf — deployment, config, operations"),
    ("generate_iso25010_report", "Generate technical-reference-iso25010.pdf — ISO/IEC 25010 compliance report"),
    ("generate_all_pdfs", "Generate all three PDF documents at once"),
];

fn main() -> io::Result<()> {
    let stdin = io::stdin().lock();
    let mut stdout = io::stdout().lock();
    let mut lines = stdin.lines();

    while let Some(Ok(line)) = lines.next() {
        if line.trim().is_empty() { continue; }

        let req: RpcRequest = match serde_json::from_str(&line) {
            Ok(r) => r,
            Err(e) => {
                let err = RpcResponse {
                    jsonrpc: "2.0".into(),
                    id: None,
                    result: None,
                    error: Some(RpcError { code: -32700, message: format!("Parse error: {}", e) }),
                };
                writeln!(stdout, "{}", serde_json::to_string(&err).unwrap())?;
                stdout.flush()?;
                continue;
            }
        };

        let resp = handle(&req);
        writeln!(stdout, "{}", serde_json::to_string(&resp).unwrap())?;
        stdout.flush()?;
    }
    Ok(())
}

fn handle(req: &RpcRequest) -> RpcResponse {
    match req.method.as_str() {
        "initialize" => RpcResponse {
            jsonrpc: "2.0".into(),
            id: req.id.clone(),
            result: Some(json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "pdf-gen-rust", "version": "1.0.0"}
            })),
            error: None,
        },
        "tools/list" => {
            let tools: Vec<Value> = TOOLS.iter().map(|(name, desc)| {
                json!({
                    "name": name,
                    "description": desc,
                    "inputSchema": {"type": "object", "properties": {}}
                })
            }).collect();
            RpcResponse {
                jsonrpc: "2.0".into(),
                id: req.id.clone(),
                result: Some(json!({"tools": tools})),
                error: None,
            }
        },
        "tools/call" => {
            let params = req.params.as_ref();
            let tool_name = params.and_then(|p| p.get("name")).and_then(|n| n.as_str()).unwrap_or("");
            match tool_name {
                "generate_technical_specification" => tool_result(pdf::generate_tech_spec()),
                "generate_operations_manual" => tool_result(pdf::generate_ops_manual()),
                "generate_iso25010_report" => tool_result(pdf::generate_iso25010_report()),
                "generate_all_pdfs" => tool_result(pdf::generate_all()),
                _ => RpcResponse {
                    jsonrpc: "2.0".into(),
                    id: req.id.clone(),
                    result: None,
                    error: Some(RpcError { code: -32601, message: format!("Unknown tool: {}", tool_name) }),
                },
            }
        },
        "notifications/initialized" => RpcResponse {
            jsonrpc: "2.0".into(), id: None, result: Some(json!({})), error: None,
        },
        _ => RpcResponse {
            jsonrpc: "2.0".into(),
            id: req.id.clone(),
            result: None,
            error: Some(RpcError { code: -32601, message: format!("Unknown method: {}", req.method) }),
        },
    }
}

fn tool_result(result: Result<String, String>) -> RpcResponse {
    match result {
        Ok(msg) => RpcResponse {
            jsonrpc: "2.0".into(),
            id: Some(json!(1)),
            result: Some(json!({
                "content": [{"type": "text", "text": msg}]
            })),
            error: None,
        },
        Err(e) => RpcResponse {
            jsonrpc: "2.0".into(),
            id: Some(json!(1)),
            result: None,
            error: Some(RpcError { code: -32000, message: e }),
        },
    }
}
