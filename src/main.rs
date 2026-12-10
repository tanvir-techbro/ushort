mod cli;
mod router;
mod store;

fn start_server() -> Result<(), String> {
    let app = router::create_router();

    tokio::runtime::Runtime::new()
        .map_err(|e| e.to_string())?
        .block_on(async {
            let mut port: u16 = 8080;
            let listener = loop {
                let addr = format!("0.0.0.0:{port}");

                match tokio::net::TcpListener::bind(&addr).await {
                    Ok(listener) => break listener,

                    Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
                        if port == u16::MAX {
                            return Err("No available ports".into());
                        }
                        port += 1;
                    }

                    Err(e) => return Err(e.to_string()),
                }
            };

            println!("Listening on http://localhost:{port}");

            axum::serve(listener, app).await.map_err(|e| e.to_string())
        })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() > 1 {
        if let Err(e) = cli::parse_cli(&args[1..]) {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    } else {
        println!("No commands given.");
        println!("Run --help, -h for more info.");
    }
}
