use tauri::Runtime;
use tauri::plugin::TauriPlugin;
use theseus::prelude::*;

use crate::api::Result;

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    tauri::plugin::Builder::<R>::new("blockium-content")
        .invoke_handler(tauri::generate_handler![
            launcher_news,
            launcher_servers
        ])
        .build()
}

/// Sidebar'da gösterilecek launcher haberleri.
#[tauri::command]
pub async fn launcher_news() -> Result<Vec<LauncherNews>> {
    Ok(blockium_content::news().await?)
}

/// "Oynayabileceğin sunucular" listesi.
#[tauri::command]
pub async fn launcher_servers() -> Result<Vec<LauncherServer>> {
    Ok(blockium_content::servers().await?)
}
