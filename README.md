# static-files-rocket

Rocket responder for embedding `static-files` resources.

## Usage

```toml
[dependencies]
rocket = "0.5"
static-files = "0.3.1"
static-files-rocket = "0.5"

[build-dependencies]
static-files = "0.3.1"
```

```rust, ignore
use static_files_rocket::ResourceFiles;

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

#[rocket::get("/")]
fn root(files: &rocket::State<ResourceFiles>) -> ResourceFiles {
    files.inner().clone()
}

#[rocket::get("/<path..>")]
fn files(path: rocket::http::uri::PathBuf, files: &rocket::State<ResourceFiles>) -> ResourceFiles {
    let _ = path;
    files.inner().clone()
}

let rocket = rocket::build()
    .manage(ResourceFiles::new("/", generate()))
    .mount("/", rocket::routes![root, files]);
```

## Version compatibility

- Crate version tracks the `rocket` line (`0.5.x` for `rocket` `0.5.x`).
- `static-files` API lines are separate Cargo features: default `static-files-03`, optional legacy `static-files-02`.
- Adding a new `static-files` compatibility line is an additive feature; changing the default or removing a line is a breaking version change.
- Supports `do_not_resolve_defaults()`, `resolve_not_found_to(...)`, and `resolve_not_found_to_root()` with ETag/conditional request handling.
