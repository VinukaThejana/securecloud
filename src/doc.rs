use crate::{handler, schemas::error, schemas::health, schemas::patient};
use utoipa::{
    Modify, OpenApi,
    openapi::security::{Http, HttpAuthScheme, SecurityScheme},
};

#[derive(OpenApi)]
#[openapi(
    paths(
        handler::health,
        handler::patient::create,
        handler::patient::list,
        handler::patient::get_by_id,
        handler::patient::delete_by_id,
    ),
    components(
        schemas(
            error::Response,
            health::Response,
            patient::CreatePatientRequest,
            patient::PatientResponse,
        )
    ),
    servers(
        (url = "/api", description = "Base URL for the Encrypted Patient Records API")
    ),
    tags(
        (
            name = "Encrypted Patient Records API",
            description = "API documentation for the Encrypted Patient Records API. This documentation provides details about the available endpoints, request and response formats, and authentication requirements."
        )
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
