use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, ToSchema)]
pub struct PatientSummary {
    #[schema(example = "123e4567-e89b-12d3-a456-426614174000")]
    pub id: Uuid,

    #[schema(example = "2026-03-26T16:22:55Z")]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug)]
pub struct PatientRow {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
    pub name_ciphertext: String,
    pub name_nonce: String,
    pub diagnosis_ciphertext: String,
    pub diagnosis_nonce: String,
    pub notes_ciphertext: String,
    pub notes_nonce: String,
}
