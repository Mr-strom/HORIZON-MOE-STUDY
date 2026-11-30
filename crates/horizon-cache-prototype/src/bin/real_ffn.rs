fn main() {
    use std::io::Read;
    if std::env::args().len() != 1 {
        std::process::exit(2);
    }
    let mut input = vec![0; 4079616];
    let mut stream = std::io::stdin().lock();
    let mut extra = [0u8; 1];
    if stream.read_exact(&mut input).is_err() || stream.read(&mut extra).unwrap_or(1) != 0 {
        eprintln!("Exact three-projection input required.");
        std::process::exit(2);
    }
    #[cfg(windows)]
    match horizon_cache_prototype::real_ffn::run(input) {
        Ok(v) => {
            let text = serde_json::to_string(&v).unwrap();
            assert!(text.len() <= 1048576);
            println!("{text}");
        }
        Err(e) => {
            eprintln!("Real FFN rejected: {e}");
            std::process::exit(1);
        }
    }
    #[cfg(not(windows))]
    std::process::exit(2);
}
