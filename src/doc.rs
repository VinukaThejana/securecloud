use crate::{handler, schemas::error, schemas::health, schemas::patient};
use utoipa::{
    Modify, OpenApi,
    openapi::security::{Http, HttpAuthScheme, SecurityScheme},
};

#[derive(OpenApi)]
#[openapi(
    paths(
        handler::health,
        handler::patient::create_patient,
    ),
    components(
        schemas(
            error::Response,
            health::Response,
            patient::CreatePatientRequest,
            patient::CreatePatientResponse,
        )
    ),
    servers(
        (url = "/api", description = "API Gateway")
    ),
    tags(
        (name = "API Documentation", description = "")
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

pub struct SecurityAddon;
impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "bearer_auth", // This name must be one in #[utoipa::path]
            SecurityScheme::Http(Http::new(HttpAuthScheme::Bearer)),
        );
    }
}
