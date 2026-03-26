use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct PatientSummary {
    pub id: Uuid,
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
