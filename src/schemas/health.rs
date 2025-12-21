use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct Response {
    /// status of the service
    #[schema(example = "healthy")]
    pub status: &'static str,
}

impl Response {
    pub fn new(status: &'static str) -> Self {
        Response { status }
    }
}
