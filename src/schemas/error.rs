use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct Response {
    /// Status of the response
    #[schema(example = "error")]
    pub status: String,

    /// Detailed message about the error, this can be shown to the user
    #[schema(example = "the reason for the error")]
    pub message: String,
}
