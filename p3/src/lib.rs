//! Async HTTP components for Wassel (WASI 0.3.0).
//!
//! ```no_run
//! use wassel_sdk_p3::{Request, http::Response};
//!
//! async fn hello(_: Request) -> Response<String> {
//!     Response::new("Hello!".into())
//! }
//!
//! wassel_sdk_p3::export!(hello);
//! ```

use http_body_util::{BodyExt, Limited};

pub use http;
#[doc(hidden)]
pub use wasip3;
pub use wasip3::http_compat::Request;

/// Export an async function accepting a streaming [`Request`] and returning
/// an `http::Response` with an `http_body::Body`, e.g. `String`.
#[macro_export]
macro_rules! export {
    ($handler:path) => {
        const _: () = {
            use $crate::wasip3::{exports::http::handler::Guest, http::types, http_compat};

            struct Service;
            impl Guest for Service {
                async fn handle(
                    request: types::Request,
                ) -> Result<types::Response, types::ErrorCode> {
                    let request = http_compat::http_from_wasi_request(request)?;
                    http_compat::http_into_wasi_response($handler(request).await)
                }
            }
            $crate::wasip3::http::service::export!(Service);
        };
    };
}

/// Buffer a UTF-8 request, including chunked input, with a byte limit.
/// On failure return a response suitable for sending directly to the client.
pub async fn read_text(
    request: Request,
    limit: usize,
) -> Result<Request<String>, http::Response<String>> {
    let (parts, body) = request.into_parts();
    let bytes = Limited::new(body, limit)
        .collect()
        .await
        .map_err(|error| {
            if error.is::<http_body_util::LengthLimitError>() {
                error_response(http::StatusCode::PAYLOAD_TOO_LARGE)
            } else {
                error_response(http::StatusCode::BAD_REQUEST)
            }
        })?
        .to_bytes();
    let text = String::from_utf8(bytes.into())
        .map_err(|_| error_response(http::StatusCode::BAD_REQUEST))?;
    Ok(Request::from_parts(parts, text))
}

fn error_response(status: http::StatusCode) -> http::Response<String> {
    let mut response = http::Response::new(String::new());
    *response.status_mut() = status;
    response
}

#[cfg(feature = "sql")]
mod bindings {
    wit_bindgen::generate!({
        path: "guest-wit",
        inline: "package wassel:client; world client { import wassel:database/sql@0.1.0; }",
        world: "client",
        generate_all,
    });
}

/// Host SQL interface. Bind text parameters positionally; NULL columns are `None`.
#[cfg(feature = "sql")]
pub use bindings::wassel::database::sql;
