#[cfg(windows)]
fn main() {
    if let Err(error) = horizon_core::inference::worker_main() {
        eprintln!("Inference worker: {error}");
        std::process::exit(1);
    }
}
#[cfg(not(windows))]
fn main() {
    panic!("Windows-only inference worker");
}
