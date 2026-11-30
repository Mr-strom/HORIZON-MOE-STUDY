#[cfg(windows)]
#[path = "../research/real_moe.rs"]
mod research;
fn main() {
    #[cfg(windows)]
    if let Err(e) = research::main_run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
    #[cfg(not(windows))]
    {
        eprintln!("Windows CPU fixture only");
        std::process::exit(1);
    }
}
