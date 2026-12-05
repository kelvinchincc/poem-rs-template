// __LICENSE__

use poem_openapi::payload::Json;

use crate::types::responses::ErrorResponse;

#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error("Conflict: {0}")]
    Conflict(String),
    #[error("Not Found: {0}")]
    NotFound(String),
    #[error("Not Implemented: {0}")]
    NotImplemented(String),
    #[error("Bad Request: {0}")]
    BadRequest(String),
    #[error("Unauthorized: {0}")]
    Unauthorized(String),
    #[error("Internal Server Error: {}", _0.as_deref().unwrap_or("Internal Server Error"))]
    InternalServerError(Option<String>),
}

#[allow(unused)]
/// Creates a `ServiceError` variant with an optional message.
pub fn create_err<E>(variant: impl FnOnce(Json<ErrorResponse>) -> E, msg: Option<String>) -> E {
    let body = match msg {
        Some(m) => ErrorResponse::from(m),
        None => ErrorResponse::from("Something went wrong".to_string()),
    };
    variant(Json(body))
}

#[macro_export]
macro_rules! api_errors {
    ($vis:vis $name:ident { $($variant:ident = $status:literal => $desc:literal),* $(,)? }) => {
        #[derive(Debug, poem_openapi::ApiResponse)]
        $vis enum $name {
            $(
                #[doc = $desc]
                #[oai(status = $status)]
                $variant(poem_openapi::payload::Json<$crate::types::responses::ErrorResponse>),
            )*
            /// Internal server error
            #[oai(status = 500)]
            InternalServerError(poem_openapi::payload::Json<$crate::types::responses::ErrorResponse>),
        }

        impl Default for $name {
            /// Returns a default `InternalServerError` response.
            fn default() -> Self {
                Self::InternalServerError(poem_openapi::payload::Json($crate::types::responses::ErrorResponse::internal_default()))
            }
        }

        impl From<String> for $name {
            /// Converts a string into an `InternalServerError` response.
            fn from(message: String) -> Self {
                Self::InternalServerError(poem_openapi::payload::Json($crate::types::responses::ErrorResponse::from(message)))
            }
        }

        impl From<color_eyre::Report> for $name {
            /// Converts a `color_eyre::Report` into an `InternalServerError` response.
            fn from(e: color_eyre::Report) -> Self {
                log::error!("Internal server error: {e:?}");
                Self::InternalServerError(poem_openapi::payload::Json($crate::types::responses::ErrorResponse::internal_default()))
            }
        }

        impl From<$crate::error::service::ServiceError> for $name {
            /// Converts a `ServiceError` into the corresponding API error response.
            fn from(e: $crate::error::service::ServiceError) -> Self {
                use $crate::error::service::ServiceError;
                use $crate::types::responses::ErrorResponse;
                use poem_openapi::payload::Json;

                match e {
                    $( ServiceError::$variant(m) => Self::$variant(Json(m.into())), )*

                    // Explicit 500 from the service layer: use its message, or the default
                    ServiceError::InternalServerError(m) => {
                        log::error!("Internal server error: {m:?}");
                        let body = match m {
                            Some(msg) => ErrorResponse::from(msg),
                            None => ErrorResponse::internal_default(),
                        };
                        Self::InternalServerError(Json(body))
                    }

                    // Any ServiceError variant this endpoint didn't declare
                    #[allow(unreachable_patterns)]
                    other => {
                        log::error!("Unmapped service error: {other}");
                        Self::InternalServerError(Json(ErrorResponse::internal_default()))
                    }
                }
            }
        }
    };
}

api_errors!(pub NotImplementedError {
    NotImplemented = 501 => "The requested operation is not implemented",
});

impl NotImplementedError {
    pub fn new(msg: Option<String>) -> Self {
        create_err(
            Self::NotImplemented,
            msg.or_else(|| {
                "The requested operation is not implemented"
                    .to_string()
                    .into()
            }),
        )
    }

    pub fn default() -> Self {
        Self::new(None)
    }
}
