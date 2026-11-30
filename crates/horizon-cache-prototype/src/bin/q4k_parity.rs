fn main() {
    if std::env::args().len() != 1 {
        eprintln!("Fixed Q4_K memory fixture: no paths or arguments accepted.");
        std::process::exit(2);
    }
    #[cfg(windows)]
    match horizon_cache_prototype::q4k_parity::run() {
        Ok(value) => {
            let report = serde_json::to_string(&value).unwrap();
            assert!(report.len() <= 524288, "bounded raw report");
            println!("{report}");
        }
        Err(error) => {
            eprintln!("Q4_K parity failed: {error}");
            std::process::exit(1);
        }
    }
    #[cfg(not(windows))]
    {
        eprintln!("Pinned Windows ggml CPU libraries required.");
        std::process::exit(2);
    }
}
