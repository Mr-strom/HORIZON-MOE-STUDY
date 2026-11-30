fn main() {
    if std::env::args().nth(1).is_some() {
        eprintln!("Fixed native synthetic fixture only");
        std::process::exit(1);
    }
    match horizon_cache_prototype::exact_routing::run_native_seam() {
        Ok(v) => {
            let s = serde_json::to_string(&v).expect("fixed report");
            assert!(s.len() <= 4 * 1024 * 1024);
            println!("{s}");
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
