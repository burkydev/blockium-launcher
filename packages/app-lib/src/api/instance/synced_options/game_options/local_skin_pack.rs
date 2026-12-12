//! Enables or disables the local skin resource pack in `options.txt`.

use super::options_file::{GameOptionsDocument, options_path, read_document};
use super::resource_pack_options::folder_pack_entry;
use super::write_shared_settings::remember_synced_file;
use crate::state::{InstanceMetadata, State};
use crate::util::io;

/// The resource pack folder the app writes into the instance.
pub(crate) const LOCAL_SKIN_PACK_DIR: &str = "blockium-local-skin";

/// Adds or removes the local skin pack from the instance's pack list.
///
/// Entries use the same folder-pack identifiers the game writes itself, so packs
/// the player enabled by hand stay untouched.
pub(crate) async fn set_local_skin_pack_enabled(
    metadata: &InstanceMetadata,
    enabled: bool,
    state: &State,
) -> crate::Result<()> {
    let _guard = state.synced_options.lock().await;
    let path = options_path(metadata, state);
    let (mut document, input_bytes) = if path.exists() {
        read_document(&path).await?
    } else {
        let document =
            GameOptionsDocument::for_instance(metadata, state).await?;
        (
            document.unwrap_or_else(GameOptionsDocument::empty),
            Vec::new(),
        )
    };

    let pack_id = folder_pack_entry(metadata, LOCAL_SKIN_PACK_DIR);
    let legacy_pack_id = LOCAL_SKIN_PACK_DIR.to_string();
    let entries: Vec<String> = document
        .value("resourcePacks")
        .map(serde_json::from_str)
        .transpose()?
        .unwrap_or_default();

    let present = entries
        .iter()
        .any(|entry| entry == &pack_id || entry == &legacy_pack_id);
    let mut incompatible: Vec<String> = document
        .value("incompatibleResourcePacks")
        .map(serde_json::from_str)
        .transpose()?
        .unwrap_or_default();
    let blocked = incompatible
        .iter()
        .any(|entry| entry == &pack_id || entry == &legacy_pack_id);
    if enabled == present && !blocked {
        return Ok(());
    }

    if enabled != present {
        let mut updated = entries
            .into_iter()
            .filter(|entry| entry != &pack_id && entry != &legacy_pack_id)
            .collect::<Vec<_>>();
        if enabled {
            updated.push(pack_id.clone());
        }
        document.set(
            "resourcePacks",
            &serde_json::to_string(&updated)?,
            true,
        )?;
    }
    if blocked {
        incompatible
            .retain(|entry| entry != &pack_id && entry != &legacy_pack_id);
        document.set(
            "incompatibleResourcePacks",
            &serde_json::to_string(&incompatible)?,
            true,
        )?;
    }

    let output_bytes = document.serialize()?;
    if output_bytes != input_bytes {
        io::write(&path, &output_bytes).await?;
    }
    remember_synced_file(&metadata.instance.id, &output_bytes, state).await?;

    Ok(())
}
