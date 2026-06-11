//! Built-in tools, all scoped to the workspace root (or an agent's sub-scope).

use crate::error::{AppError, AppResult};
use crate::model::ToolDescriptor;
use crate::workspace::Workspace;
use serde_json::{json, Value};

pub fn descriptors() -> Vec<ToolDescriptor> {
    fn d(name: &str, desc: &str, dangerous: bool) -> ToolDescriptor {
        ToolDescriptor {
            name: name.into(),
            description: desc.into(),
            source: "builtin".into(),
            server_id: None,
            dangerous,
        }
    }
    vec![
        d("fs_read", "Read a UTF-8 text file within the workspace.", false),
        d("fs_list", "List the contents of a directory within the workspace.", false),
        d("fs_write", "Create or overwrite a text file within the workspace.", true),
        d("shell_exec", "Run a shell command in the workspace root.", true),
        d("web_fetch", "Fetch the text content of a URL.", false),
        d("web_search", "Search the web and return top results.", false),
    ]
}

pub fn is_builtin(name: &str) -> bool {
    descriptors().iter().any(|d| d.name == name)
}

pub fn is_dangerous(name: &str) -> bool {
    descriptors()
        .iter()
        .find(|d| d.name == name)
        .map(|d| d.dangerous)
        .unwrap_or(false)
}

/// JSON schema advertised to models for a built-in tool.
pub fn schema(name: &str) -> Value {
    match name {
        "fs_read" => json!({
            "type": "object",
            "properties": { "path": { "type": "string", "description": "Relative path within the workspace." } },
            "required": ["path"]
        }),
        "fs_list" => json!({
            "type": "object",
            "properties": { "path": { "type": "string", "description": "Relative directory path. Defaults to workspace root." } }
        }),
        "fs_write" => json!({
            "type": "object",
            "properties": {
                "path": { "type": "string" },
                "content": { "type": "string" }
            },
            "required": ["path", "content"]
        }),
        "shell_exec" => json!({
            "type": "object",
            "properties": { "command": { "type": "string", "description": "Command line to execute." } },
            "required": ["command"]
        }),
        "web_fetch" => json!({
            "type": "object",
            "properties": { "url": { "type": "string" } },
            "required": ["url"]
        }),
        "web_search" => json!({
            "type": "object",
            "properties": { "query": { "type": "string" } },
            "required": ["query"]
        }),
        _ => json!({ "type": "object", "properties": {} }),
    }
}

pub async fn execute(
    workspace: &Workspace,
    scope: Option<&str>,
    name: &str,
    args: &Value,
) -> AppResult<String> {
    match name {
        "fs_read" => {
            let path = arg_str(args, "path")?;
            let resolved = workspace.resolve_scoped(scope, &path)?;
            let content = tokio::fs::read_to_string(&resolved).await?;
            Ok(truncate(&content, 100_000))
        }
        "fs_list" => {
            let path = args
                .get("path")
                .and_then(|v| v.as_str())
                .unwrap_or(".")
                .to_string();
            let resolved = workspace.resolve_scoped(scope, &path)?;
            let mut entries = tokio::fs::read_dir(&resolved).await?;
            let mut out = Vec::new();
            while let Some(e) = entries.next_entry().await? {
                let kind = if e.file_type().await.map(|t| t.is_dir()).unwrap_or(false) {
                    "dir"
                } else {
                    "file"
                };
                out.push(format!("{} [{}]", e.file_name().to_string_lossy(), kind));
            }
            out.sort();
            Ok(out.join("\n"))
        }
        "fs_write" => {
            let path = arg_str(args, "path")?;
            let content = arg_str(args, "content")?;
            let resolved = workspace.resolve_scoped(scope, &path)?;
            if let Some(parent) = resolved.parent() {
                tokio::fs::create_dir_all(parent).await?;
            }
            tokio::fs::write(&resolved, content.as_bytes()).await?;
            Ok(format!("Wrote {} bytes to {}", content.len(), path))
        }
        "shell_exec" => {
            let command = arg_str(args, "command")?;
            let base = match scope {
                Some(s) if !s.is_empty() => workspace.root.join(s),
                _ => workspace.root.clone(),
            };
            let output = run_shell(&command, &base).await?;
            Ok(truncate(&output, 60_000))
        }
        "web_fetch" => {
            let url = arg_str(args, "url")?;
            let body = reqwest::get(&url).await?.text().await?;
            Ok(truncate(&strip_html(&body), 80_000))
        }
        "web_search" => {
            let query = arg_str(args, "query")?;
            web_search(&query).await
        }
        other => Err(AppError::Tool(format!("unknown built-in tool: {other}"))),
    }
}

fn arg_str(args: &Value, key: &str) -> AppResult<String> {
    args.get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| AppError::Tool(format!("missing argument '{key}'")))
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}\n... [truncated {} bytes]", &s[..max], s.len() - max)
    }
}

#[cfg(windows)]
async fn run_shell(command: &str, cwd: &std::path::Path) -> AppResult<String> {
    let out = tokio::process::Command::new("cmd")
        .arg("/C")
        .arg(command)
        .current_dir(cwd)
        .output()
        .await?;
    Ok(format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    ))
}

#[cfg(not(windows))]
async fn run_shell(command: &str, cwd: &std::path::Path) -> AppResult<String> {
    let out = tokio::process::Command::new("sh")
        .arg("-c")
        .arg(command)
        .current_dir(cwd)
        .output()
        .await?;
    Ok(format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    ))
}

async fn web_search(query: &str) -> AppResult<String> {
    // Lightweight search via DuckDuckGo's HTML endpoint (no API key required).
    let url = format!(
        "https://html.duckduckgo.com/html/?q={}",
        urlencoding(query)
    );
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (compatible; ADE/0.1)")
        .build()?;
    let body = client.get(&url).send().await?.text().await?;
    let mut results = Vec::new();
    for chunk in body.split("result__a").skip(1).take(8) {
        if let Some(start) = chunk.find('>') {
            let rest = &chunk[start + 1..];
            if let Some(end) = rest.find("</a>") {
                let title = strip_html(&rest[..end]);
                if !title.trim().is_empty() {
                    results.push(format!("- {}", title.trim()));
                }
            }
        }
    }
    if results.is_empty() {
        Ok("No results found.".into())
    } else {
        Ok(results.join("\n"))
    }
}

fn urlencoding(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            b' ' => "+".to_string(),
            _ => format!("%{:02X}", b),
        })
        .collect()
}

/// Naive HTML tag stripper for fetched pages.
fn strip_html(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    let mut in_script = false;
    let lower = html.to_lowercase();
    let bytes = html.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if lower[i..].starts_with("<script") || lower[i..].starts_with("<style") {
            in_script = true;
        }
        if in_script && (lower[i..].starts_with("</script") || lower[i..].starts_with("</style")) {
            in_script = false;
        }
        let c = bytes[i] as char;
        if c == '<' {
            in_tag = true;
        } else if c == '>' {
            in_tag = false;
        } else if !in_tag && !in_script {
            out.push(c);
        }
        i += 1;
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}
