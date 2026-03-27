use crate::{
    config::state::AppState,
    crypto::{decrypt, encrypt},
    database,
    error::AppError,
    schemas::{
        self,
        patient::{CreatePatientRequest, PatientResponse, PatientSummaryResponse},
    },
    util::extractor::ValidatedJson,
};
use axum::{
    Json,
    extract::{Path, State},
    response::IntoResponse,
};
use uuid::Uuid;

#[utoipa::path(
    post,
    path = "/patients",
    tag = "Patients",
    request_body = CreatePatientRequest,
    responses(
        (status = 201, description = "patient created successfully", body = PatientResponse),
        (status = 400, description = "validation failed", body = schemas::error::Response),
        (status = 401, description = "unauthorized", body = schemas::error::Response),
        (status = 500, description = "internal server error", body = schemas::error::Response)
    )
)]
pub async fn create(
    State(state): State<AppState>,
    ValidatedJson(payload): ValidatedJson<CreatePatientRequest>,
) -> Result<Json<PatientResponse>, AppError> {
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

    Ok(Json(PatientResponse::new(
        row.id,
        row.created_at,
        payload.name,
        payload.diagnosis,
        payload.notes,
    )))
}

#[utoipa::path(
    get,
    path = "/patients",
    tag = "Patients",
    responses(
        (status = 200, description = "list of patients retrieved successfully", body = [PatientSummaryResponse]),
        (status = 401, description = "unauthorized", body = schemas::error::Response),
        (status = 500, description = "internal server error", body = schemas::error::Response)
    )
)]
pub async fn list(State(state): State<AppState>) -> Result<Json<PatientSummaryResponse>, AppError> {
    let summaries = database::patient::list(&state.pool).await?;

    Ok(Json(summaries.into()))
}

#[utoipa::path(
    get,
    path = "/patients/{id}",
    tag = "Patients",
    params(
        ("id" = Uuid, Path, description = "the patient's unique identifier")
    ),
    responses(
        (status = 200, description = "patient details retrieved successfully", body = PatientResponse),
        (status = 400, description = "invalid patient ID", body = schemas::error::Response),
        (status = 401, description = "unauthorized", body = schemas::error::Response),
        (status = 404, description = "patient not found", body = schemas::error::Response),
        (status = 500, description = "internal server error", body = schemas::error::Response)
    )
)]
pub async fn get_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let key = &state.master_key;

    let row = database::patient::get(&state.pool, id)
        .await?
        .ok_or(AppError::not_found("patient not found"))?;

    let name = decrypt(key, &row.name_ciphertext, &row.name_nonce)?;
    let diagnosis = decrypt(key, &row.diagnosis_ciphertext, &row.diagnosis_nonce)?;
    let notes = decrypt(key, &row.notes_ciphertext, &row.notes_nonce)?;

    Ok(Json(PatientResponse::new(
        row.id,
        row.created_at,
        name,
        diagnosis,
        notes,
    )))
}

#[utoipa::path(
    delete,
    path = "/patients/{id}",
    tag = "Patients",
    params(
        ("id" = Uuid, Path, description = "the patient's unique identifier")
    ),
    responses(
        (status = 200, description = "patient deleted successfully"),
        (status = 400, description = "invalid patient ID", body = schemas::error::Response),
        (status = 401, description = "unauthorized", body = schemas::error::Response),
        (status = 404, description = "patient not found", body = schemas::error::Response),
        (status = 500, description = "internal server error", body = schemas::error::Response)
    )
)]
pub async fn delete_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    database::patient::delete(&state.pool, id).await?;

    Ok(Json(()))
}
