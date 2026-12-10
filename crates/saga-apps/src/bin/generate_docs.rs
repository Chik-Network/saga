fn main() {
    if let Err(err) = saga_apps::generate_docs() {
        eprintln!("{err}");
        std::process::exit(1);
    }
}
