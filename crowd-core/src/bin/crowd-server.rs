//! El servidor sin ventana: para probar en desarrollo o correrlo en otra máquina.
//! Muestra en la terminal las direcciones del público y del operador.

#[tokio::main]
async fn main() {
    let (core, port) = match crowd_core::start(Box::new(crowd_core::core::NoHost)).await {
        Ok(x) => x,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    println!("{} {}", crowd_core::model::NOMBRE_APP, crowd_core::model::VERSION);
    println!("Operador: http://127.0.0.1:{port}/operador/?k={}", core.token);
    for u in core.phone_urls() {
        println!("Público:  {}", u["url"].as_str().unwrap_or(""));
    }
    if let Ok(f) = std::env::var("PX_TOKEN_FILE") {
        let _ = std::fs::write(f, format!("{port} {}", core.token));
    }
    tokio::signal::ctrl_c().await.ok();
}
