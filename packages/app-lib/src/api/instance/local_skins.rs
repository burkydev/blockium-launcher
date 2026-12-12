//! Local-only player skins for offline accounts.
//!
//! An offline account has no Mojang profile, so the game draws one of its own
//! built-in default skins, chosen from the player UUID. The selected skin is
//! written over that one built-in texture through a resource pack, so the local
//! player sees it without uploading anything or changing anyone else's profile.

use super::synced_options::game_options::{
    LOCAL_SKIN_PACK_DIR, set_local_skin_pack_enabled,
};
use super::synced_options::instance_dir;
use super::synced_packs::PackFormat;
use crate::ErrorKind;
use crate::api::data::Credentials;
use crate::state::{InstanceMetadata, State};
use crate::util::io;

/// The built-in default player textures, in `DefaultPlayerSkin` order.
const DEFAULT_SKIN_TEXTURES: [&str; 18] = [
    "entity/player/slim/alex",
    "entity/player/slim/ari",
    "entity/player/slim/efe",
    "entity/player/slim/kai",
    "entity/player/slim/makena",
    "entity/player/slim/noor",
    "entity/player/slim/steve",
    "entity/player/slim/sunny",
    "entity/player/slim/zuri",
    "entity/player/wide/alex",
    "entity/player/wide/ari",
    "entity/player/wide/efe",
    "entity/player/wide/kai",
    "entity/player/wide/makena",
    "entity/player/wide/noor",
    "entity/player/wide/steve",
    "entity/player/wide/sunny",
    "entity/player/wide/zuri",
];

/// Matches `UUID#hashCode`, which folds the four halves of the UUID together.
fn uuid_hash_code(player_id: uuid::Uuid) -> i32 {
    let bits = player_id.as_u128();
    let folded = ((bits >> 64) as u64) ^ bits as u64;
    ((folded >> 32) as i32) ^ folded as i32
}

/// The built-in texture the game draws this player UUID with.
///
/// `DefaultPlayerSkin#get` indexes its table with
/// `floorMod(profileId.hashCode(), 18)`.
fn default_skin_texture(player_id: uuid::Uuid) -> &'static str {
    let index = uuid_hash_code(player_id)
        .rem_euclid(DEFAULT_SKIN_TEXTURES.len() as i32);
    DEFAULT_SKIN_TEXTURES[index as usize]
}

/// The texture file the pack replaces for the given built-in skin.
///
/// The flat `entity/steve.png` and `entity/alex.png` textures used before 22w42a
/// are shared by every player, so they are left alone to avoid changing how
/// other players look.
fn texture_path(skin_texture: &str) -> String {
    format!("assets/minecraft/textures/{skin_texture}.png")
}

/// The resource pack format the instance's game expects.
fn pack_metadata(format: PackFormat, instance_name: &str) -> String {
    let description = format!("{instance_name} skin (Blockium)");
    let pack = if format.major >= 65 {
        // `max_format` as a bare number accepts every minor version of that
        // major, so a game patch that bumps its minor stays compatible.
        serde_json::json!({
            "description": description,
            "min_format": [format.major, format.minor],
            "max_format": format.major,
        })
    } else {
        serde_json::json!({
            "description": description,
            "pack_format": format.major,
        })
    };
    serde_json::json!({ "pack": pack }).to_string()
}

/// The oldest resource pack format with per-player default skin textures.
///
/// 22w42a (1.19.3, format 12) replaced the flat `entity/steve.png` layout with
/// one texture per built-in skin, which is what lets a pack change only the
/// local player's appearance.
const MIN_PACK_FORMAT: u64 = 12;

async fn instance_pack_format(
    metadata: &InstanceMetadata,
    state: &State,
) -> Option<PackFormat> {
    super::synced_packs::game_format(metadata, state)
        .await
        .ok()
        .flatten()
        .filter(|format| format.major >= MIN_PACK_FORMAT)
}

/// Writes the pack for this instance and enables it in `options.txt`.
///
/// Passing `None` removes a previously written pack and disables it again.
/// Instances whose game has no per-player default textures get no pack either,
/// so an old skin pack is cleaned up rather than left enabled.
pub(crate) async fn apply_local_skin(
    metadata: &InstanceMetadata,
    texture_blob: Option<&[u8]>,
    player_id: uuid::Uuid,
    state: &State,
) -> crate::Result<()> {
    let root = instance_dir(metadata, state);
    let pack_dir = root.join("resourcepacks").join(LOCAL_SKIN_PACK_DIR);

    let format = instance_pack_format(metadata, state).await;
    let Some((texture_blob, format)) = texture_blob.zip(format) else {
        io::remove_dir_all(pack_dir).await.ok();
        return set_local_skin_pack_enabled(metadata, false, state).await;
    };

    let texture = local_skin_texture(texture_blob)?;
    let target = pack_dir.join(texture_path(default_skin_texture(player_id)));

    io::remove_dir_all(pack_dir.clone()).await.ok();
    io::create_dir_all(pack_dir.clone()).await?;
    if let Some(parent) = target.parent() {
        io::create_dir_all(parent).await?;
    }
    io::write(&target, &texture).await?;

    io::write(
        pack_dir.join("pack.mcmeta"),
        pack_metadata(format, &metadata.instance.name).as_bytes(),
    )
    .await?;

    set_local_skin_pack_enabled(metadata, true, state).await
}

/// Turns a skin PNG into the 64x64 texture the game draws.
fn local_skin_texture(texture_blob: &[u8]) -> crate::Result<Vec<u8>> {
    let skin = modrinth_skin_rendering::SkinTexture::from_png(texture_blob)
        .map_err(|_| ErrorKind::InvalidSkinTexture)?;
    let texture = skin
        .normalized()
        .to_png()
        .map_err(|_| ErrorKind::InvalidPng)?;
    Ok(texture)
}

/// Applies the selected offline skin to an instance right before it launches.
///
/// Online accounts keep Mojang's own skin handling, so nothing is written.
pub(crate) async fn apply_for_launch(instance_id: &str) -> crate::Result<()> {
    let state = State::get().await?;
    let Some(credentials) =
        Credentials::get_default_credential(&state.pool).await?
    else {
        return Ok(());
    };
    if !credentials.is_offline() {
        return Ok(());
    }

    let metadata = crate::state::get_instance(instance_id, &state.pool)
        .await?
        .ok_or(ErrorKind::InputError("unknown instance".to_string()))?;
    let texture = match crate::api::minecraft_skins::offline_skin_texture_key(
        &state,
        &credentials,
    )
    .await?
    {
        Some(texture_key) => {
            crate::api::minecraft_skins::offline_skin_texture(
                &state,
                credentials.offline_profile.id,
                &texture_key,
            )
            .await?
        }
        None => None,
    };

    apply_local_skin(
        &metadata,
        texture.as_deref(),
        credentials.offline_profile.id,
        &state,
    )
    .await
}
