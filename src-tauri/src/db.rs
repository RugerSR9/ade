//! SQLite persistence via sqlx. Uses runtime queries (no compile-time DB needed).

use crate::error::AppResult;
use crate::model::*;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Row, SqlitePool};
use std::path::Path;

#[derive(Clone)]
pub struct Db {
    pool: SqlitePool,
}

impl Db {
    /// Open (and create if missing) a SQLite database at `path`.
    pub async fn connect(path: &Path) -> AppResult<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        // Use filename() rather than a URI so Windows paths (with `C:\`) parse.
        let opts = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .foreign_keys(true);

        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(opts)
            .await?;

        let db = Db { pool };
        db.migrate().await?;
        Ok(db)
    }

    async fn migrate(&self) -> AppResult<()> {
        // raw_sql runs all statements in the schema (query() would only run the first).
        sqlx::raw_sql(SCHEMA).execute(&self.pool).await?;
        Ok(())
    }

    // ---- Sessions ----

    pub async fn upsert_session(&self, s: &AgentSession) -> AppResult<()> {
        sqlx::query(
            r#"INSERT INTO sessions
                (id, title, provider, model, status, parent_id, task_id, system_prompt,
                 allowed_tools, workspace_scope, created_at, updated_at, tokens_in, tokens_out, cost_usd)
               VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)
               ON CONFLICT(id) DO UPDATE SET
                 title=excluded.title, status=excluded.status, model=excluded.model,
                 system_prompt=excluded.system_prompt, allowed_tools=excluded.allowed_tools,
                 workspace_scope=excluded.workspace_scope, updated_at=excluded.updated_at,
                 tokens_in=excluded.tokens_in, tokens_out=excluded.tokens_out, cost_usd=excluded.cost_usd"#,
        )
        .bind(&s.id)
        .bind(&s.title)
        .bind(s.provider.as_str())
        .bind(&s.model)
        .bind(s.status.as_str())
        .bind(&s.parent_id)
        .bind(&s.task_id)
        .bind(&s.system_prompt)
        .bind(serde_json::to_string(&s.allowed_tools)?)
        .bind(&s.workspace_scope)
        .bind(s.created_at)
        .bind(s.updated_at)
        .bind(s.tokens_in as i64)
        .bind(s.tokens_out as i64)
        .bind(s.cost_usd)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn list_sessions(&self) -> AppResult<Vec<AgentSession>> {
        let rows = sqlx::query("SELECT * FROM sessions ORDER BY created_at ASC")
            .fetch_all(&self.pool)
            .await?;
        rows.iter().map(row_to_session).collect()
    }

    pub async fn delete_session(&self, id: &str) -> AppResult<()> {
        sqlx::query("DELETE FROM messages WHERE session_id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        sqlx::query("DELETE FROM sessions WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    // ---- Messages ----

    pub async fn insert_message(&self, m: &Message) -> AppResult<()> {
        sqlx::query(
            r#"INSERT INTO messages
                (id, session_id, role, content, tool_calls, tool_call_id, created_at, tokens_in, tokens_out)
               VALUES (?,?,?,?,?,?,?,?,?)
               ON CONFLICT(id) DO UPDATE SET content=excluded.content, tool_calls=excluded.tool_calls,
                 tokens_in=excluded.tokens_in, tokens_out=excluded.tokens_out"#,
        )
        .bind(&m.id)
        .bind(&m.session_id)
        .bind(m.role.as_str())
        .bind(&m.content)
        .bind(match &m.tool_calls {
            Some(tc) => Some(serde_json::to_string(tc)?),
            None => None,
        })
        .bind(&m.tool_call_id)
        .bind(m.created_at)
        .bind(m.tokens_in.map(|v| v as i64))
        .bind(m.tokens_out.map(|v| v as i64))
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn get_messages(&self, session_id: &str) -> AppResult<Vec<Message>> {
        let rows = sqlx::query("SELECT * FROM messages WHERE session_id = ? ORDER BY created_at ASC")
            .bind(session_id)
            .fetch_all(&self.pool)
            .await?;
        rows.iter().map(row_to_message).collect()
    }

    // ---- Goals & tasks ----

    pub async fn upsert_goal(&self, g: &Goal) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO goals (id, prompt, status, created_at) VALUES (?,?,?,?)
             ON CONFLICT(id) DO UPDATE SET status=excluded.status",
        )
        .bind(&g.id)
        .bind(&g.prompt)
        .bind(g.status.as_str())
        .bind(g.created_at)
        .execute(&self.pool)
        .await?;
        for t in &g.tasks {
            self.upsert_task(t).await?;
        }
        Ok(())
    }

    pub async fn upsert_task(&self, t: &Task) -> AppResult<()> {
        sqlx::query(
            r#"INSERT INTO tasks (id, goal_id, title, description, status, depends_on, assigned_agent_id, scope, result)
               VALUES (?,?,?,?,?,?,?,?,?)
               ON CONFLICT(id) DO UPDATE SET status=excluded.status,
                 assigned_agent_id=excluded.assigned_agent_id, result=excluded.result"#,
        )
        .bind(&t.id)
        .bind(&t.goal_id)
        .bind(&t.title)
        .bind(&t.description)
        .bind(t.status.as_str())
        .bind(serde_json::to_string(&t.depends_on)?)
        .bind(&t.assigned_agent_id)
        .bind(&t.scope)
        .bind(&t.result)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn list_goals(&self) -> AppResult<Vec<Goal>> {
        let grows = sqlx::query("SELECT * FROM goals ORDER BY created_at DESC")
            .fetch_all(&self.pool)
            .await?;
        let mut goals = Vec::new();
        for g in &grows {
            let id: String = g.get("id");
            let trows = sqlx::query("SELECT * FROM tasks WHERE goal_id = ?")
                .bind(&id)
                .fetch_all(&self.pool)
                .await?;
            let tasks: AppResult<Vec<Task>> = trows.iter().map(row_to_task).collect();
            goals.push(Goal {
                id,
                prompt: g.get("prompt"),
                status: TaskStatus::from_str(&g.get::<String, _>("status")),
                created_at: g.get("created_at"),
                tasks: tasks?,
            });
        }
        Ok(goals)
    }

    // ---- Settings (key/value JSON) ----

    pub async fn get_kv(&self, key: &str) -> AppResult<Option<String>> {
        let row = sqlx::query("SELECT value FROM kv WHERE key = ?")
            .bind(key)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(|r| r.get::<String, _>("value")))
    }

    pub async fn set_kv(&self, key: &str, value: &str) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO kv (key, value) VALUES (?,?) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
        )
        .bind(key)
        .bind(value)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    // ---- MCP servers ----

    pub async fn list_mcp_servers(&self) -> AppResult<Vec<McpServerConfig>> {
        let rows = sqlx::query("SELECT config FROM mcp_servers")
            .fetch_all(&self.pool)
            .await?;
        rows.iter()
            .map(|r| Ok(serde_json::from_str(&r.get::<String, _>("config"))?))
            .collect()
    }

    pub async fn upsert_mcp_server(&self, cfg: &McpServerConfig) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO mcp_servers (id, config) VALUES (?,?)
             ON CONFLICT(id) DO UPDATE SET config=excluded.config",
        )
        .bind(&cfg.id)
        .bind(serde_json::to_string(cfg)?)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn delete_mcp_server(&self, id: &str) -> AppResult<()> {
        sqlx::query("DELETE FROM mcp_servers WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    // ---- Remembered tool permissions ----

    pub async fn remember_permission(&self, tool: &str, approved: bool) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO tool_permissions (tool_name, approved) VALUES (?,?)
             ON CONFLICT(tool_name) DO UPDATE SET approved=excluded.approved",
        )
        .bind(tool)
        .bind(approved as i64)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn remembered_permission(&self, tool: &str) -> AppResult<Option<bool>> {
        let row = sqlx::query("SELECT approved FROM tool_permissions WHERE tool_name = ?")
            .bind(tool)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(|r| r.get::<i64, _>("approved") != 0))
    }
}

fn row_to_session(r: &sqlx::sqlite::SqliteRow) -> AppResult<AgentSession> {
    let allowed: String = r.get("allowed_tools");
    Ok(AgentSession {
        id: r.get("id"),
        title: r.get("title"),
        provider: parse_provider(&r.get::<String, _>("provider")),
        model: r.get("model"),
        status: AgentStatus::from_str(&r.get::<String, _>("status")),
        parent_id: r.get("parent_id"),
        task_id: r.get("task_id"),
        system_prompt: r.get("system_prompt"),
        allowed_tools: serde_json::from_str(&allowed).unwrap_or_default(),
        workspace_scope: r.get("workspace_scope"),
        created_at: r.get("created_at"),
        updated_at: r.get("updated_at"),
        tokens_in: r.get::<i64, _>("tokens_in") as u32,
        tokens_out: r.get::<i64, _>("tokens_out") as u32,
        cost_usd: r.get("cost_usd"),
    })
}

fn row_to_message(r: &sqlx::sqlite::SqliteRow) -> AppResult<Message> {
    let tool_calls: Option<String> = r.get("tool_calls");
    Ok(Message {
        id: r.get("id"),
        session_id: r.get("session_id"),
        role: Role::from_str(&r.get::<String, _>("role")),
        content: r.get("content"),
        tool_calls: match tool_calls {
            Some(s) => serde_json::from_str(&s).ok(),
            None => None,
        },
        tool_call_id: r.get("tool_call_id"),
        created_at: r.get("created_at"),
        tokens_in: r.get::<Option<i64>, _>("tokens_in").map(|v| v as u32),
        tokens_out: r.get::<Option<i64>, _>("tokens_out").map(|v| v as u32),
    })
}

fn row_to_task(r: &sqlx::sqlite::SqliteRow) -> AppResult<Task> {
    let depends: String = r.get("depends_on");
    Ok(Task {
        id: r.get("id"),
        goal_id: r.get("goal_id"),
        title: r.get("title"),
        description: r.get("description"),
        status: TaskStatus::from_str(&r.get::<String, _>("status")),
        depends_on: serde_json::from_str(&depends).unwrap_or_default(),
        assigned_agent_id: r.get("assigned_agent_id"),
        scope: r.get("scope"),
        result: r.get("result"),
    })
}

fn parse_provider(s: &str) -> ProviderKind {
    match s {
        "openai" => ProviderKind::Openai,
        "xai" => ProviderKind::Xai,
        "cli" => ProviderKind::Cli,
        _ => ProviderKind::Anthropic,
    }
}

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS sessions (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    provider TEXT NOT NULL,
    model TEXT NOT NULL,
    status TEXT NOT NULL,
    parent_id TEXT,
    task_id TEXT,
    system_prompt TEXT,
    allowed_tools TEXT NOT NULL DEFAULT '[]',
    workspace_scope TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    tokens_in INTEGER NOT NULL DEFAULT 0,
    tokens_out INTEGER NOT NULL DEFAULT 0,
    cost_usd REAL NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS messages (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL,
    role TEXT NOT NULL,
    content TEXT NOT NULL,
    tool_calls TEXT,
    tool_call_id TEXT,
    created_at INTEGER NOT NULL,
    tokens_in INTEGER,
    tokens_out INTEGER
);
CREATE INDEX IF NOT EXISTS idx_messages_session ON messages(session_id);

CREATE TABLE IF NOT EXISTS goals (
    id TEXT PRIMARY KEY,
    prompt TEXT NOT NULL,
    status TEXT NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS tasks (
    id TEXT PRIMARY KEY,
    goal_id TEXT NOT NULL,
    title TEXT NOT NULL,
    description TEXT NOT NULL,
    status TEXT NOT NULL,
    depends_on TEXT NOT NULL DEFAULT '[]',
    assigned_agent_id TEXT,
    scope TEXT NOT NULL DEFAULT '',
    result TEXT
);
CREATE INDEX IF NOT EXISTS idx_tasks_goal ON tasks(goal_id);

CREATE TABLE IF NOT EXISTS kv (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS mcp_servers (
    id TEXT PRIMARY KEY,
    config TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tool_permissions (
    tool_name TEXT PRIMARY KEY,
    approved INTEGER NOT NULL
);
"#;
