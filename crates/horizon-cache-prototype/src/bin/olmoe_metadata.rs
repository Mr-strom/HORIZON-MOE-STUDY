fn main() {
    if std::env::args().len() != 1 {
        eprintln!("Fixed cached descriptors only; no paths/network/model inputs.");
        std::process::exit(2);
    }
    #[cfg(windows)]
    match horizon_cache_prototype::olmoe_metadata::run() {
        Ok(v) => {
            let s = serde_json::to_string(&v).unwrap();
            assert!(s.len() <= 65536);
            println!("{s}");
        }
        Err(e) => {
            eprintln!("Metadata adapter failed: {e}");
            std::process::exit(1);
        }
    }
    #[cfg(not(windows))]
    {
        eprintln!("Windows research feature required.");
        std::process::exit(2);
    }
}
