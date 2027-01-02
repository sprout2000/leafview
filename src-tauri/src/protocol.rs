//! Serves images to the webview: image://localhost/{encoded path}[?thumb]

use std::{fs, path::Path};

use percent_encoding::percent_decode_str;
use tauri::{
    Runtime, UriSchemeContext, UriSchemeResponder,
    http::{Request, Response, StatusCode, header},
};

use crate::{convert, files, sniff::Format, thumbnails};

pub const SCHEME: &str = "image";

pub fn handle<R: Runtime>(
    _ctx: UriSchemeContext<'_, R>,
    request: Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    let is_thumbnail = request.uri().query() == Some("thumb");
    let task = move || {
        let response = respond(&request).unwrap_or_else(|status| {
            Response::builder()
                .status(status)
                .body(Vec::new())
                .expect("a valid response")
        });
        responder.respond(response);
    };

    // Thumbnails are requested by the dozen: make only as many at a time as
    // there are cores. An image to be shown does not wait for them.
    if is_thumbnail {
        rayon::spawn(task);
    } else {
        tauri::async_runtime::spawn_blocking(task);
    }
}

fn respond(request: &Request<Vec<u8>>) -> Result<Response<Vec<u8>>, StatusCode> {
    let uri = request.uri();
    let path = percent_decode_str(uri.path().trim_start_matches('/'))
        .decode_utf8()
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let path = Path::new(path.as_ref());

    // Only images are served, never other files.
    let format = files::format_of(path).ok_or(StatusCode::NOT_FOUND)?;

    let thumbnail = if uri.query() == Some("thumb") {
        // The webview may still be able to show what cannot be decoded here.
        thumbnails::get(path, format)
    } else {
        None
    };

    let (mime, body) = match thumbnail {
        Some(png) => (Format::Png.mime(), png),
        None if convert::needs_conversion(format) => {
            let png = convert::to_png(path, format).map_err(|err| {
                eprintln!("{}: {err}", path.display());
                StatusCode::UNPROCESSABLE_ENTITY
            })?;
            (Format::Png.mime(), png)
        }
        None => {
            let body = fs::read(path).map_err(|_| StatusCode::NOT_FOUND)?;
            (format.mime(), body)
        }
    };

    Response::builder()
        .header(header::CONTENT_TYPE, mime)
        .header(header::CACHE_CONTROL, "no-cache")
        .body(body)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
