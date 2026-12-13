pub mod app;
pub mod assets;
pub mod components;
pub use mandu_core::editor_lists;
pub mod provider;
pub mod state;

pub use app::{App, AppProps, MANDU_ICON_DATA_URI};
pub use provider::{
    LocalVaultProvider, NotePayload, ProviderError, RemoteVaultProvider, VaultItem, VaultProvider,
};
pub use state::{MobileState, NoteEntry, ViewMode};

/// Retorna o nome do pacote mobile
pub fn package_name() -> &'static str {
    env!("CARGO_PKG_NAME")
}
