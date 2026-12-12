//! Panelden yönetilen launcher içeriği: sidebar haberleri ve sunucu listesi.

pub use crate::state::blockium_content::{LauncherNews, LauncherServer};

/// Sidebar'da gösterilecek son haberler.
pub async fn news() -> crate::Result<Vec<LauncherNews>> {
    crate::state::blockium_content::news().await
}

/// "Oynayabileceğin sunucular" listesi.
pub async fn servers() -> crate::Result<Vec<LauncherServer>> {
    crate::state::blockium_content::servers().await
}
