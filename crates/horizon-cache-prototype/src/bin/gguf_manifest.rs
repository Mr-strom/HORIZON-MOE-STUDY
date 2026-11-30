fn main() {
    if std::env::args().len() != 1 {
        eprintln!("Fixed in-memory fixture; no inputs accepted.");
        std::process::exit(2);
    }
    #[cfg(windows)]
    match horizon_cache_prototype::gguf_manifest::run() {
        Ok(v) => {
            let s = serde_json::to_string(&v).unwrap();
            assert!(s.len() <= 262144, "bounded report");
            println!("{s}");
        }
        Err(e) => {
            eprintln!("GGUF manifest fixture failed: {e}");
            std::process::exit(1);
        }
    }
    #[cfg(not(windows))]
    {
        eprintln!("Pinned Windows CPU libraries required.");
        std::process::exit(2);
    }
}
