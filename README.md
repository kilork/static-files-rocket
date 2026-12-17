# static-files-rocket

[Rocket](https://docs.rs/rocket/0.5/rocket/) responder integration for embedding and serving [`static-files`](https://docs.rs/static-files/0.3.3/static_files/) resources.

## Features

- Compile-time embedded assets through `static-files` and `build.rs`.
- `ResourceFiles` implements Rocket's [`Responder`](https://docs.rs/rocket/0.5/rocket/response/trait.Responder.html), including for shared references.
- ETag handling with `If-None-Match` (`304`) and `If-Match` (`412`).
- `GET`/`HEAD`, `index.html`, and SPA fallback support.
- Explicit `static-files` 0.2/0.3 compatibility features.

## Installation

```toml
[dependencies]
rocket = "0.5"
static-files = "0.3.3"
static-files-rocket = "0.5"

[build-dependencies]
static-files = "0.3.3"
```

Legacy compatibility build:

```toml
static-files-rocket = { version = "0.5", default-features = false, features = ["static-files-02"] }
```

## Quick start

Add `build.rs`:

```rust, no_run
use static_files::resource_dir;

fn main() -> std::io::Result<()> {
    resource_dir("./static").build()
}
```

Mount the responder in `src/main.rs`:

```rust, ignore
use rocket::{routes, State};
use static_files_rocket::ResourceFiles;
use std::path::PathBuf;

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

#[rocket::get("/")]
fn index(files: &State<ResourceFiles>) -> ResourceFiles {
    files.inner().clone()
}

#[rocket::get("/<path..>")]
fn asset(_path: PathBuf, files: &State<ResourceFiles>) -> ResourceFiles {
    files.inner().clone()
}

#[rocket::launch]
fn rocket() -> _ {
    rocket::build()
        .manage(ResourceFiles::new("/", generate()).resolve_not_found_to_root())
        .mount("/", routes![index, asset])
}
```

## Runnable example

A complete project is available in [`examples/demo`](https://github.com/kilork/static-files-rocket/tree/main/examples/demo):

```bash
cd examples/demo
cargo run
```

The demo serves `http://127.0.0.1:8080`:

```bash
curl -i http://127.0.0.1:8080/
curl -i http://127.0.0.1:8080/app.js
curl -i http://127.0.0.1:8080/missing-page   # SPA fallback to index.html
```

Because Rocket dispatches methods before invoking a responder, mount matching routes for the methods you want to serve; unmatched methods receive Rocket's normal routing response.

## Configuration and behavior

- `ResourceFiles::new("/", generate())` creates the responder mounted at `/`.
- `.resolve_not_found_to_root()` serves `index.html` for missing paths; `.resolve_not_found_to("app.html")` uses a custom SPA entry point.
- `.do_not_resolve_defaults()` disables directory-to-`index.html` resolution.
- Embedded responses include `Content-Type` and `ETag`, and honor `If-None-Match`/`If-Match`.
- A `HEAD` request returns headers without the response body.

## Version compatibility

- Crate version tracks the [`rocket`](https://docs.rs/rocket/0.5/rocket/) line (`0.5.x` for [`rocket`](https://docs.rs/rocket/0.5/rocket/) `0.5.x`).
- Default feature: `static-files-03`; optional legacy feature: `static-files-02`.
- Incompatible `static-files` API lines are additive features; changing defaults or removing a line is a breaking version change.

## License

Dual-licensed under `MIT` or the [Unlicense](http://unlicense.org/).
