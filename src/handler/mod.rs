pub mod patient;

use crate::schemas::health;
use axum::{
    Json,
    http::{StatusCode, header},
    response::IntoResponse,
};

/// Health check endpoint
///
/// # Purpose
/// Indicates whether the service is running and ready to accept requests.
/// Use this endpoint for:
/// - Load balancer health checks
/// - Container orchestration readiness probes (Kubernetes, ECS, etc.)
/// - Uptime monitoring and alerting systems
///
/// # Implementation Notes
/// Currently returns a static healthy response. Consider adding checks for:
/// - Database connectivity
/// - External API availability
/// - Message queue connections
/// - Cache availability
/// - Disk space or memory constraints
#[utoipa::path(
    get,
    path = "/health",
    responses(
        (status = 200, description = "Service is healthy", body = health::Response),
        (status = 500, description = "Service is unhealthy", body = health::Response)
    )
)]
pub async fn health() -> impl IntoResponse {
    // NOTE: Add health check logic for all third party services here

    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/json")],
        Json(health::Response::new("healthy")),
    )
}
