use crate::{
    config::state::AppState,
    crypto::encrypt,
    database,
    error::AppError,
    schemas::{
        self,
        patient::{CreatePatientRequest, CreatePatientResponse},
    },
    util::extractor::ValidatedJson,
};
use axum::{Json, extract::State, http::StatusCode};

#[utoipa::path(
    post,
    path = "/patients/create",
    tag = "Patients",
    request_body = CreatePatientRequest,
    responses(
        (status = 201, description = "patient created successfully", body = CreatePatientResponse),
        (status = 400, description = "validation failed", body = schemas::error::Response),
        (status = 401, description = "unauthorized", body = schemas::error::Response),
        (status = 500, description = "internal server error", body = schemas::error::Response)
    )
)]
pub async fn create_patient(
    State(state): State<AppState>,
    ValidatedJson(payload): ValidatedJson<CreatePatientRequest>,
) -> Result<(StatusCode, Json<CreatePatientResponse>), AppError> {
    let key = &state.master_key;

    let enc_name = encrypt(key, &payload.name)?;
    let enc_diagnosis = encrypt(key, &payload.diagnosis)?;
    let enc_notes = encrypt(key, &payload.notes)?;

    let id = database::patient::insert(
        &state.pool,
        &enc_name.ciphertext,
        &enc_name.nonce,
        &enc_diagnosis.ciphertext,
        &enc_diagnosis.nonce,
        &enc_notes.ciphertext,
        &enc_notes.nonce,
    )
    .await?;

    let row = database::patient::get(&state.pool, id)
        .await?
        .ok_or(AppError::not_found("patient not found after creation"))?;

    Ok((
        StatusCode::CREATED,
        Json(CreatePatientResponse {
            id: row.id,
            created_at: row.created_at,
            name: payload.name,
            diagnosis: payload.diagnosis,
            notes: payload.notes,
        }),
    ))
}
