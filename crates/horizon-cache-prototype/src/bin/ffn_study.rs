fn main() {
    if std::env::args().len() != 1 {
        std::process::exit(2);
    }
    #[cfg(windows)]
    match horizon_cache_prototype::ffn_study::run() {
        Ok(v) => {
            let report = serde_json::to_string(&v).unwrap();
            assert!(report.len() <= 1024 * 1024);
            println!("{report}");
        }
        Err(e) => {
            eprintln!("Synthetic FFN failed: {e}");
            std::process::exit(1);
        }
    }
    #[cfg(not(windows))]
    std::process::exit(2);
}
