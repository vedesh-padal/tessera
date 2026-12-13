fn main() {
    if let Err(error) = tess_daemon::run() {
        eprintln!("tessera-engine: {error}");
        std::process::exit(1);
    }
}
