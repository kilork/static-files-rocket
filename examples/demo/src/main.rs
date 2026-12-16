use rocket::State;
use static_files_rocket::ResourceFiles;
use std::path::PathBuf;

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

#[rocket::get("/")]
fn index(files: &State<ResourceFiles>) -> ResourceFiles {
    files.inner().clone()
}

#[rocket::get("/<path..>")]
fn asset(path: PathBuf, files: &State<ResourceFiles>) -> ResourceFiles {
    let _ = path;
    files.inner().clone()
}

#[rocket::launch]
fn rocket() -> _ {
    let files = ResourceFiles::new("/", generate()).resolve_not_found_to_root();
    rocket::build()
        .configure(
            rocket::Config::figment()
                .merge(("address", "127.0.0.1"))
                .merge(("port", 8080)),
        )
        .manage(files)
        .mount("/", rocket::routes![index, asset])
}
