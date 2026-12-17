//! [`rocket`] responder for [`static-files`](https://docs.rs/static-files/0.3.5/static_files/) embedded resources.
//!
//! Store [`ResourceFiles`] in [`rocket::State`] and return a clone from a GET route:
//!
//! ```rust, ignore
//! #[rocket::get("/<path..>")]
//! fn static_files(files: &rocket::State<ResourceFiles>) -> ResourceFiles {
//!     files.inner().clone()
//! }
//! ```
//!
//! # Compatibility
//!
//! Incompatible `static-files` releases are supported through additive Cargo
//! features (`static-files-02`, `static-files-03`, ...). The crate version
//! tracks the supported [`rocket`] major/minor line.

mod compat;

use std::{io::Cursor, sync::Arc};

use rocket::{
    http::{Method, Status},
    request::Request,
    response::{Responder, Response},
};

pub use compat::{
    decide_response, if_match_matches, if_none_match_matches, normalize_path, resolve_resource,
    DefaultResourceFiles, PathError, ResourceFile, ResourceFilesCollection, ResponseDecision,
    INDEX_HTML, METHOD_NOT_ALLOWED_BODY, NOT_FOUND_BODY,
};

/// [`rocket`] responder serving embedded static resources.
pub struct ResourceFiles<C = DefaultResourceFiles> {
    path: String,
    files: Arc<C>,
    resolve_defaults: bool,
    not_found_resolves_to: Option<String>,
}

impl<C> Clone for ResourceFiles<C> {
    fn clone(&self) -> Self {
        Self {
            path: self.path.clone(),
            files: Arc::clone(&self.files),
            resolve_defaults: self.resolve_defaults,
            not_found_resolves_to: self.not_found_resolves_to.clone(),
        }
    }
}

impl<C> ResourceFiles<C> {
    /// Creates a responder mounted at `path` (for example `/` or `/static`).
    #[must_use]
    pub fn new(path: &str, files: C) -> Self {
        Self {
            path: path.trim_end_matches('/').to_string(),
            files: Arc::new(files),
            resolve_defaults: true,
            not_found_resolves_to: None,
        }
    }

    /// Disables resolving `.../` to `.../index.html`.
    #[must_use]
    pub fn do_not_resolve_defaults(mut self) -> Self {
        self.resolve_defaults = false;
        self
    }

    /// Resolves missing resources to `path`.
    #[must_use]
    pub fn resolve_not_found_to<S: Into<String>>(mut self, path: S) -> Self {
        self.not_found_resolves_to = Some(path.into());
        self
    }

    /// Resolves missing resources to `index.html`.
    #[must_use]
    pub fn resolve_not_found_to_root(self) -> Self {
        self.resolve_not_found_to(INDEX_HTML)
    }
}

impl<C> ResourceFiles<C>
where
    C: ResourceFilesCollection,
{
    fn relative_path<'a>(&self, request_path: &'a str) -> Option<&'a str> {
        if self.path.is_empty() {
            return Some(request_path);
        }
        if request_path == self.path {
            return Some("/");
        }
        let rest = request_path.strip_prefix(&self.path)?;
        rest.starts_with('/').then_some(rest)
    }

    fn build<'r>(&self, req: &'r Request<'_>) -> Response<'static> {
        let head = req.method() == Method::Head;
        if req.method() != Method::Get && !head {
            return build_response(
                Status::new(405),
                if head { &[] } else { METHOD_NOT_ALLOWED_BODY },
                Some("text/plain"),
                None,
                Some(("Allow", "GET, HEAD")),
            );
        }

        let Some(request_path) = self.relative_path(req.uri().path().as_str()) else {
            return not_found(head);
        };
        let if_match = req.headers().get_one("If-Match");
        let if_none_match = req.headers().get_one("If-None-Match");

        match resolve_resource(
            self.files.as_ref(),
            request_path,
            self.resolve_defaults,
            self.not_found_resolves_to.as_deref(),
        ) {
            Ok(Some(resource)) => {
                let decision = decide_response(resource, if_match, if_none_match);
                let body = if head { &[] } else { decision.body };
                build_response(
                    Status::new(decision.status),
                    body,
                    Some(decision.content_type),
                    Some(decision.etag.as_str()),
                    None,
                )
            }
            Ok(None) => not_found(head),
            Err(_) => build_response(
                Status::new(400),
                if head { &[] } else { b"Bad request" },
                Some("text/plain"),
                None,
                None,
            ),
        }
    }
}

fn not_found(head: bool) -> Response<'static> {
    build_response(
        Status::new(404),
        if head { &[] } else { NOT_FOUND_BODY },
        Some("text/plain"),
        None,
        None,
    )
}

fn build_response(
    status: Status,
    body: &'static [u8],
    content_type: Option<&str>,
    etag: Option<&str>,
    extra_header: Option<(&'static str, &'static str)>,
) -> Response<'static> {
    let mut builder = Response::build();
    builder.status(status);
    if let Some(content_type) = content_type {
        builder.raw_header("Content-Type", content_type.to_string());
    }
    if let Some(etag) = etag {
        builder.raw_header("ETag", etag.to_string());
    }
    if let Some((name, value)) = extra_header {
        builder.raw_header(name, value);
    }
    builder.sized_body(body.len(), Cursor::new(body));
    builder.finalize()
}

impl<'r, C> Responder<'r, 'static> for ResourceFiles<C>
where
    C: ResourceFilesCollection + Send + Sync + 'static,
{
    fn respond_to(self, request: &'r Request<'_>) -> rocket::response::Result<'static> {
        Ok(self.build(request))
    }
}

impl<'r, C> Responder<'r, 'static> for &'r ResourceFiles<C>
where
    C: ResourceFilesCollection + Send + Sync + 'static,
{
    fn respond_to(self, request: &'r Request<'_>) -> rocket::response::Result<'static> {
        Ok(self.build(request))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(all(feature = "static-files-02", not(feature = "static-files-03")))]
    use static_files_02::Resource;
    #[cfg(feature = "static-files-03")]
    use static_files_03::Resource;

    fn files() -> DefaultResourceFiles {
        let mut files = DefaultResourceFiles::new();
        files.insert(
            "index.html",
            Resource {
                data: b"<h1>Hello</h1>",
                modified: 7,
                mime_type: "text/html",
            },
        );
        files
    }

    #[rocket::get("/")]
    fn root(files: &rocket::State<ResourceFiles>) -> ResourceFiles {
        files.inner().clone()
    }

    #[test]
    fn serves_root_and_rejects_methods() {
        let rocket = rocket::build()
            .manage(ResourceFiles::new("/", files()))
            .mount("/", rocket::routes![root]);
        let client = rocket::local::blocking::Client::tracked(rocket).unwrap();
        let response = client.get("/").dispatch();
        assert_eq!(response.status(), Status::new(200));
        assert_eq!(
            response.headers().get_one("Content-Type"),
            Some("text/html")
        );
        assert_eq!(response.headers().get_one("ETag"), Some("\"e:7\""));
        assert_eq!(
            response.into_bytes().as_deref(),
            Some(&b"<h1>Hello</h1>"[..])
        );
    }
}
