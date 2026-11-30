fn main() {
    if std::env::args().len() != 1 {
        eprintln!("This fixed in-memory fixture accepts no paths or arguments.");
        std::process::exit(2);
    }
    #[cfg(windows)]
    match horizon_cache_prototype::ggml_parity::run() {
        Ok(report) => {
            let text = serde_json::to_string_pretty(&report).unwrap();
            assert!(text.len() <= 262144, "bounded report");
            println!("{text}");
        }
        Err(error) => {
            eprintln!("ggml parity failed: {error}");
            std::process::exit(1);
        }
    }
    #[cfg(not(windows))]
    {
        eprintln!("This fixture requires the pinned existing Windows CPU DLLs.");
        std::process::exit(2);
    }
}
