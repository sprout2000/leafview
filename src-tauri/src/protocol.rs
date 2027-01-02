//! Serves images to the webview: image://localhost/{encoded path}[?thumb]

use std::{fs, path::Path};

use percent_encoding::percent_decode_str;
use tauri::{
    Runtime, UriSchemeContext, UriSchemeResponder,
    http::{Request, Response, StatusCode, header},
};

use crate::{convert, files};

pub const SCHEME: &str = "image";

pub fn handle<R: Runtime>(
    _ctx: UriSchemeContext<'_, R>,
    request: Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    tauri::async_runtime::spawn_blocking(move || {
        let response = respond(&request).unwrap_or_else(|status| {
            Response::builder()
                .status(status)
                .body(Vec::new())
                .expect("a valid response")
        });
        responder.respond(response);
    });
}

fn respond(request: &Request<Vec<u8>>) -> Result<Response<Vec<u8>>, StatusCode> {
    let uri = request.uri();
    let path = percent_decode_str(uri.path().trim_start_matches('/'))
        .decode_utf8()
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let path = Path::new(path.as_ref());

    // Only images are served, never other files.
    let format = files::format_of(path).ok_or(StatusCode::NOT_FOUND)?;

    let (mime, body) = if convert::needs_conversion(format) {
        let thumbnail = uri.query() == Some("thumb");
        let png = convert::to_png(path, format, thumbnail).map_err(|err| {
            eprintln!("{}: {err}", path.display());
            StatusCode::UNPROCESSABLE_ENTITY
        })?;
        ("image/png", png)
    } else {
        let body = fs::read(path).map_err(|_| StatusCode::NOT_FOUND)?;
        (format.mime(), body)
    };

    Response::builder()
        .header(header::CONTENT_TYPE, mime)
        .header(header::CACHE_CONTROL, "no-cache")
        .body(body)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
