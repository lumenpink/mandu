pub mod config;
pub mod routes;
pub mod state;

pub use config::ServerConfig;
pub use routes::create_app;
pub use state::AppState;

/// Retorna o identificador de pacote do servidor
pub fn package_name() -> &'static str {
    env!("CARGO_PKG_NAME")
}
