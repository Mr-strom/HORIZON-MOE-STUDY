fn main() {
    let args = std::env::args().skip(1).take(2).collect::<Vec<_>>();
    let result = match args.as_slice() {
        [] => horizon_cache_prototype::exact_routing::run(),
        [arg] if arg == "--trace" => horizon_cache_prototype::exact_routing::run_traced(),
        _ => Err("Only optional --trace is supported".into()),
    };
    match result {
        Ok(v) => {
            let s = serde_json::to_string(&v).expect("fixed report");
            assert!(s.len() <= 4 * 1024 * 1024, "bounded report");
            println!("{s}");
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
