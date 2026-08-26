use serde::{Serialize, Serializer};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Duomenų bazės klaida: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("I/O klaida: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON serializavimo klaida: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Validacijos klaida: {0}")]
    Validation(String),

    #[error("Nerasta: {0}")]
    NotFound(String),

    #[error("Konfliktas: {0}")]
    Conflict(String),

    #[error("Dokumentas užrakintas (išrašytas dokumentas yra nekintamas): {0}")]
    ImmutableLock(String),

    #[error("Šifravimo/saugumo klaida: {0}")]
    Crypto(String),

    #[error("Atsarginės kopijos klaida: {0}")]
    Backup(String),

    #[error("PDF generavimo klaida: {0}")]
    Pdf(String),

    #[error("Neleistina operacija: {0}")]
    InvalidOperation(String),
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("AppError", 2)?;
        let code = match self {
            AppError::Database(_) => "DATABASE_ERROR",
            AppError::Io(_) => "IO_ERROR",
            AppError::Json(_) => "JSON_ERROR",
            AppError::Validation(_) => "VALIDATION_ERROR",
            AppError::NotFound(_) => "NOT_FOUND",
            AppError::Conflict(_) => "CONFLICT",
            AppError::ImmutableLock(_) => "IMMUTABLE_LOCK",
            AppError::Crypto(_) => "CRYPTO_ERROR",
            AppError::Backup(_) => "BACKUP_ERROR",
            AppError::Pdf(_) => "PDF_ERROR",
            AppError::InvalidOperation(_) => "INVALID_OPERATION",
        };
        state.serialize_field("code", code)?;
        state.serialize_field("message", &self.to_string())?;
        state.end()
    }
}
