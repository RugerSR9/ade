use serde::Serialize;

/// Application-wide error type. Serializes to a plain string for the frontend.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("configuration error: {0}")]
    Config(String),

    #[error("no API key configured for provider {0}")]
    MissingApiKey(String),

    #[error("provider error: {0}")]
    Provider(String),

    #[error("no workspace is open")]
    NoWorkspace,

    #[error("agent {0} not found")]
    AgentNotFound(String),

    #[error("goal {0} not found")]
    GoalNotFound(String),

    #[error("permission denied for tool {0}")]
    PermissionDenied(String),

    #[error("path {0} is outside the workspace scope")]
    OutOfScope(String),

    #[error("tool error: {0}")]
    Tool(String),

    #[error("voice error: {0}")]
    Voice(String),

    #[error("database error: {0}")]
    Db(#[from] sqlx::Error),

    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("{0}")]
    Other(String),
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl From<anyhow::Error> for AppError {
    fn from(e: anyhow::Error) -> Self {
        AppError::Other(e.to_string())
    }
}

impl From<keyring::Error> for AppError {
    fn from(e: keyring::Error) -> Self {
        AppError::Config(format!("keyring: {e}"))
    }
}

pub type AppResult<T> = Result<T, AppError>;
