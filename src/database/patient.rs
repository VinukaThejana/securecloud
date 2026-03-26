use crate::{
    error::AppError,
    models::patient::{PatientRow, PatientSummary},
};
use anyhow::Context;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn insert(
    pool: &PgPool,
    name_ciphertext: &str,
    name_nonce: &str,
    diagnosis_ciphertext: &str,
    diagnosis_nonce: &str,
    notes_ciphertext: &str,
    notes_nonce: &str,
) -> Result<Uuid, AppError> {
    let row = sqlx::query!(
        r#"
        INSERT INTO patients (
            name_ciphertext, name_nonce,
            diagnosis_ciphertext, diagnosis_nonce,
            notes_ciphertext, notes_nonce
        )
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING id
        "#,
        name_ciphertext,
        name_nonce,
        diagnosis_ciphertext,
        diagnosis_nonce,
        notes_ciphertext,
        notes_nonce,
    )
    .fetch_one(pool)
    .await
    .context("Failed to insert patient row")?;

    Ok(row.id)
}

pub async fn get(pool: &PgPool, id: Uuid) -> Result<Option<PatientRow>, AppError> {
    let maybe = sqlx::query!(
        r#"
        SELECT
            id, created_at,
            name_ciphertext, name_nonce,
            diagnosis_ciphertext, diagnosis_nonce,
            notes_ciphertext, notes_nonce
        FROM patients
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(pool)
    .await
    .context("failed to query patient by id")?;

    Ok(maybe.map(|r| PatientRow {
        id: r.id,
        created_at: r.created_at,
        name_ciphertext: r.name_ciphertext,
        name_nonce: r.name_nonce,
        diagnosis_ciphertext: r.diagnosis_ciphertext,
        diagnosis_nonce: r.diagnosis_nonce,
        notes_ciphertext: r.notes_ciphertext,
        notes_nonce: r.notes_nonce,
    }))
}

pub async fn list(pool: &PgPool) -> Result<Vec<PatientSummary>, AppError> {
    let rows = sqlx::query!(
        r#"
        SELECT id, created_at
        FROM patients
        ORDER BY created_at DESC
        "#
    )
    .fetch_all(pool)
    .await
    .context("Failed to list patients")?;

    Ok(rows
        .into_iter()
        .map(|r| PatientSummary {
            id: r.id,
            created_at: r.created_at,
        })
        .collect())
}

pub async fn delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let result = sqlx::query!("DELETE FROM patients WHERE id = $1", id)
        .execute(pool)
        .await
        .context("Failed to delete patient")?;

    Ok(())
}
