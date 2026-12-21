mod assets;
mod auth;
mod config;
mod db;
mod i18n;
mod origin;
mod phone;
mod prefill;
mod routes;
mod token;

use tokio::net::TcpListener;

use crate::config::Config;
use crate::db::Db;
use crate::routes::AppState;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let config = match Config::from_env() {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("configuration error: {err}");
            std::process::exit(1);
        }
    };

    let db = match Db::open(&config.database_path).await {
        Ok(db) => db,
        Err(err) => {
            eprintln!("failed to open database '{}': {err}", config.database_path);
            std::process::exit(1);
        }
    };

    if let Some(ref path) = config.prefill_path {
        match prefill::load_prefill_entries(path, config.default_country_code.as_deref()) {
            Ok(Some(entries)) => match db.prefill_contacts(entries).await {
                Ok((inserted, skipped)) => {
                    println!("Prefill loaded from '{path}': {inserted} added, {skipped} skipped");
                }
                Err(err) => {
                    eprintln!("failed to import prefill contacts from '{path}': {err}");
                    std::process::exit(1);
                }
            },
            Ok(None) => {
                println!("Prefill file '{path}' not found, skipping");
            }
            Err(err) => {
                eprintln!("prefill error: {err}");
                std::process::exit(1);
            }
        }
    }

    let listener = match TcpListener::bind(&config.bind_addr).await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("failed to bind '{}': {err}", config.bind_addr);
            std::process::exit(1);
        }
    };

    let local_addr = listener.local_addr().expect("local_addr");
    println!("Ticket server listening on http://{local_addr}");
    match &config.public_origin {
        Some(origin) => {
            let proto = origin::parse_origin(origin)
                .map(|r| r.scheme)
                .unwrap_or("http");
            println!("Public origin: {origin} (protocol: {proto})");
        }
        None => println!("Public origin: derived dynamically from incoming request headers"),
    }
    println!(
        "Trust proxy headers: {}",
        if config.trust_proxy_headers {
            "enabled"
        } else {
            "disabled"
        }
    );
    println!("Admin UI: http://{local_addr}/admin (Basic Auth username: admin)");

    let app = routes::router(AppState { db, config });
    if let Err(err) = axum::serve(listener, app).await {
        eprintln!("server error: {err}");
        std::process::exit(1);
    }
}
