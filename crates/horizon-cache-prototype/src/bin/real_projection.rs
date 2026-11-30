fn main() {
    use std::io::Read;
    if std::env::args().len() != 1 {
        std::process::exit(2);
    }
    let mut b = Vec::new();
    std::io::stdin().take(1179649).read_to_end(&mut b).unwrap();
    #[cfg(windows)]
    match horizon_cache_prototype::projection_study::run(b) {
        Ok(v) => {
            let s = serde_json::to_string(&v).unwrap();
            assert!(s.len() <= 131072);
            println!("{s}");
        }
        Err(e) => {
            eprintln!("Projection rejected: {e}");
            std::process::exit(1);
        }
    }
    #[cfg(not(windows))]
    std::process::exit(2);
}
