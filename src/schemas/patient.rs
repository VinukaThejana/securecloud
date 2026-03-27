use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use crate::models::patient::PatientSummary;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreatePatientRequest {
    #[schema(example = "John Doe", min_length = 2, max_length = 100)]
    #[validate(length(
        min = 2,
        max = 100,
        message = "name must be between 2 and 100 characters"
    ))]
    pub name: String,

    #[schema(
        example = "Patient exhibits signs of severe acute respiratory distress.",
        min_length = 5,
        max_length = 255
    )]
    #[validate(length(
        min = 5,
        max = 255,
        message = "diagnosis must be between 5 and 255 characters"
    ))]
    pub diagnosis: String,

    #[schema(
        example = "Prescribed 500mg Amoxicillin. Follow up in 7 days.",
        max_length = 1000
    )]
    #[validate(length(max = 1000, message = "notes cannot exceed 1000 characters"))]
    pub notes: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PatientResponse {
    #[schema(example = "123e4567-e89b-12d3-a456-426614174000")]
    pub id: Uuid,

    #[schema(example = "2026-03-26T16:22:55Z")]
    pub created_at: DateTime<Utc>,

    #[schema(example = "John Doe")]
    pub name: String,

    #[schema(example = "Patient exhibits signs of severe acute respiratory distress.")]
    pub diagnosis: String,

    #[schema(example = "Prescribed 500mg Amoxicillin. Follow up in 7 days.")]
    pub notes: String,
}

impl PatientResponse {
    pub fn new(
        id: Uuid,
        created_at: DateTime<Utc>,
        name: String,
        diagnosis: String,
        notes: String,
    ) -> Self {
        Self {
            id,
            created_at,
            name,
            diagnosis,
            notes,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PatientSummaryResponse {
    pub patients: Vec<PatientSummary>,
}

impl From<Vec<PatientSummary>> for PatientSummaryResponse {
    fn from(patients: Vec<PatientSummary>) -> Self {
        Self { patients }
    }
}
