use axum::{
    Json,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use validator::ValidationErrors;

use crate::schemas;

pub trait StdErrorExt: std::error::Error + Send + Sync + 'static {}
impl<T> StdErrorExt for T where T: std::error::Error + Send + Sync + 'static {}

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{user_message}")]
    BadRequest {
        user_message: String,
        #[source]
        source: Option<anyhow::Error>,
    },

    #[error("{user_message}")]
    NotFound {
        user_message: String,
        #[source]
        source: Option<anyhow::Error>,
    },

    #[error("{user_message}")]
    Conflict {
        user_message: String,
        #[source]
        source: Option<anyhow::Error>,
    },

    #[error("{user_message}")]
    UniqueViolation {
        user_message: String,
        #[source]
        source: Option<anyhow::Error>,
    },

    #[error("{user_message}")]
    Unauthorized {
        user_message: String,
        #[source]
        source: Option<anyhow::Error>,
    },

    #[error("{0}")]
    Validation(#[from] ValidationErrors),

    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl AppError {
    pub fn bad_request(msg: impl Into<String>) -> Self {
        Self::BadRequest {
            user_message: msg.into(),
            source: None,
        }
    }
    pub fn bad_request_with_source<E>(msg: impl Into<String>, source: E) -> Self
    where
        E: StdErrorExt,
    {
        Self::BadRequest {
            user_message: msg.into(),
            source: Some(anyhow::Error::new(source)),
        }
    }

    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::NotFound {
            user_message: msg.into(),
            source: None,
        }
    }
    pub fn not_found_with_source<E>(msg: impl Into<String>, source: E) -> Self
    where
        E: StdErrorExt,
    {
        Self::NotFound {
            user_message: msg.into(),
            source: Some(anyhow::Error::new(source)),
        }
    }

    pub fn conflict(msg: impl Into<String>) -> Self {
        Self::Conflict {
            user_message: msg.into(),
            source: None,
        }
    }
    pub fn conflict_with_source<E>(msg: impl Into<String>, source: E) -> Self
    where
        E: StdErrorExt,
    {
        Self::Conflict {
            user_message: msg.into(),
            source: Some(anyhow::Error::new(source)),
        }
    }

    pub fn unauthorized(msg: impl Into<String>) -> Self {
        Self::Unauthorized {
            user_message: msg.into(),
            source: None,
        }
    }
    pub fn unauthorized_with_source<E>(msg: impl Into<String>, source: E) -> Self
    where
        E: StdErrorExt,
    {
        Self::Unauthorized {
            user_message: msg.into(),
            source: Some(anyhow::Error::new(source)),
        }
    }
}

impl AppError {
    pub fn from_generic_error<E>(err: E) -> Self
    where
        E: StdErrorExt,
    {
        Self::Other(anyhow::Error::new(err))
    }

    fn source_error(&self) -> Option<&anyhow::Error> {
        match self {
            AppError::BadRequest { source, .. }
            | AppError::NotFound { source, .. }
            | AppError::Conflict { source, .. }
            | AppError::UniqueViolation { source, .. }
            | AppError::Unauthorized { source, .. } => source.as_ref(),
            _ => None,
        }
    }
}

impl AppError {
    fn get_tag(&self) -> String {
        match self {
            AppError::BadRequest { .. } => String::from("bad_request"),
            AppError::NotFound { .. } => String::from("not_found"),
            AppError::Conflict { .. } => String::from("conflict"),
            AppError::UniqueViolation { .. } => String::from("unique_violation"),
            AppError::Unauthorized { .. } => String::from("unauthorized"),
            AppError::Validation(..) => String::from("validation"),
            AppError::Other(..) => String::from("other"),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let tag = self.get_tag();
        let (status_code, message) = match &self {
            AppError::BadRequest { user_message, .. } => (StatusCode::BAD_REQUEST, user_message),
            AppError::NotFound { user_message, .. } => (StatusCode::NOT_FOUND, user_message),
            AppError::Conflict { user_message, .. } => (StatusCode::CONFLICT, user_message),
            AppError::UniqueViolation { user_message, .. } => (StatusCode::CONFLICT, user_message),
            AppError::Unauthorized { user_message, .. } => (StatusCode::UNAUTHORIZED, user_message),
            AppError::Validation(validation_errors) => {
                let message = validation_errors
                    .field_errors()
                    .values()
                    .flat_map(|v| v.iter())
                    .flat_map(|e| e.message.as_ref().map(|m| m.to_string()))
                    .next()
                    .unwrap_or_else(|| "invalid input".to_string());

                (StatusCode::BAD_REQUEST, &message.to_string())
            }
            AppError::Other(error) => {
                log::error!("[{}] unexpected error : {:?}", self.get_tag(), error);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    &String::from("something went wrong"),
                )
            }
        };

        match (matches!(self, AppError::Other(_)), self.source_error()) {
            (true, Some(source)) => {
                log::error!("[{}] {}: {:?}", tag, message, source)
            }
            (true, None) => log::error!("[{}] {}", tag, message),
            (false, Some(source)) => log::info!("[{}] {}: {:?}", tag, message, source),
            (false, None) => log::info!("[{}] {}", tag, message),
        }

        (
            status_code,
            [(header::CONTENT_TYPE, "application/json")],
            Json(schemas::error::Response {
                status: tag,
                message: message.to_string(),
            }),
        )
            .into_response()
    }
}

macro_rules! impl_from_error {
    ($($t:ty),+ $(,)?) => {
        $(
            impl From<$t> for AppError {
                fn from(err: $t) -> Self {
                    Self::Other(anyhow::Error::new(err))
                }
            }
        )+
    };
}

// NOTE: add more error conversions as needed
impl_from_error!(std::io::Error,);

// TODO: Add your custom error conversions here
// impl_from_error!(your::Error, another::Error);
