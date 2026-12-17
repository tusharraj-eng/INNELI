//! Minimal stdio Language Server Protocol implementation for INNELI.
use serde_json::{Value, json};
use std::io::{self, BufRead, Read, Write};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextDocument {
    pub uri: String,
    pub text: String,
    pub version: i64,
}

pub fn diagnostics(text: &str) -> Vec<Value> {
    let mut out = Vec::new();
    let (_tokens, errors) = inl_lexer::Lexer::new(text).tokenize();
    if !errors.is_empty() {
        for e in errors {
            let line = e.span.line.saturating_sub(1) as u64;
            let col = e.span.column.saturating_sub(1) as u64;
            out.push(json!({"range":{"start":{"line":line,"character":col},"end":{"line":line,"character":col+1}},"severity":1,"source":"inneli","message":e.message}));
        }
    }
    out
}

fn send(out: &mut impl Write, message: &Value) -> io::Result<()> {
    let body = serde_json::to_vec(message).map_err(io::Error::other)?;
    write!(out, "Content-Length: {}\r\n\r\n", body.len())?;
    out.write_all(&body)?;
    out.flush()
}
fn response(id: Value, result: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"result":result})
}

/// Run an LSP server over stdin/stdout using standard Content-Length framing.
pub fn run_stdio() -> io::Result<()> {
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let stdout = io::stdout();
    let mut output = stdout.lock();
    let mut documents = std::collections::HashMap::<String, String>::new();
    loop {
        let mut length = None;
        let mut line = String::new();
        loop {
            line.clear();
            if input.read_line(&mut line)? == 0 {
                return Ok(());
            }
            if line == "\r\n" || line == "\n" {
                break;
            }
            if let Some(v) = line.strip_prefix("Content-Length:") {
                length = v.trim().parse::<usize>().ok();
            }
        }
        let Some(n) = length else {
            continue;
        };
        let mut body = vec![0; n];
        input.read_exact(&mut body)?;
        let msg: Value = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(_) => continue,
        };
        let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
        let id = msg.get("id").cloned();
        let params = &msg["params"];
        match method {
            "initialize" => {
                if let Some(id) = id {
                    send(
                        &mut output,
                        &response(
                            id,
                            json!({"capabilities":{"textDocumentSync":1,"documentFormattingProvider":false,"hoverProvider":false,"definitionProvider":false,"completionProvider":{"triggerCharacters":["."]}},"serverInfo":{"name":"INNELI Language Server","version":env!("CARGO_PKG_VERSION")}}),
                        ),
                    )?;
                }
            }
            "initialized" | "$/setTrace" => {}
            "textDocument/didOpen" | "textDocument/didChange" => {
                let doc = if method.ends_with("didOpen") {
                    &params["textDocument"]
                } else {
                    &params["textDocument"]
                };
                let uri = doc["uri"].as_str().unwrap_or("").to_owned();
                let text = if method.ends_with("didOpen") {
                    doc["text"].as_str().unwrap_or("").to_owned()
                } else {
                    params["contentChanges"]
                        .as_array()
                        .and_then(|a| a.last())
                        .and_then(|v| v["text"].as_str())
                        .unwrap_or("")
                        .to_owned()
                };
                documents.insert(uri.clone(), text.clone());
                send(
                    &mut output,
                    &json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"diagnostics":diagnostics(&text)}}),
                )?;
            }
            "textDocument/didClose" => {
                let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
                documents.remove(uri);
                send(
                    &mut output,
                    &json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"diagnostics":[]}}),
                )?;
            }
            "shutdown" => {
                if let Some(id) = id {
                    send(&mut output, &response(id, Value::Null))?;
                }
            }
            "exit" => return Ok(()),
            _ => {
                if let Some(id) = id {
                    send(&mut output, &response(id, Value::Null))?;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn document_model_is_constructible() {
        let d = TextDocument {
            uri: "file:///a.inl".into(),
            text: "".into(),
            version: 1,
        };
        assert_eq!(d.version, 1);
    }
    #[test]
    fn diagnostics_returns_array() {
        assert!(diagnostics("func main() {}\n").is_empty());
    }
}
