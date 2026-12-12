//! Blockium account API: the Discord-backed sign-in the launcher uses.
//!
//! Sign-in is a browser round trip. The launcher starts a loopback listener,
//! opens the site's login URL with the port attached, and receives a one-time
//! code back. That code is exchanged for a bearer token by [`finish_login`].

use crate::State;
use crate::state::blockium_auth::{
    BlockiumAccount, BlockiumCape, BlockiumCredentials,
};

/// The saved account, refreshed from the site when possible.
pub async fn get() -> crate::Result<Option<BlockiumCredentials>> {
    let state = State::get().await?;
    crate::state::blockium_auth::refresh(&state.pool).await
}

/// Convenience accessor for the account object alone.
pub async fn get_account() -> crate::Result<Option<BlockiumAccount>> {
    Ok(get().await?.map(|credentials| credentials.account))
}

/// Whether a saved, unexpired Blockium account exists, without a network call.
///
/// Play gating uses this so launching does not wait on the site.
pub async fn is_signed_in() -> crate::Result<bool> {
    let state = State::get().await?;
    is_signed_in_with(&state.pool).await
}

/// [`is_signed_in`] for callers that already hold the database pool.
pub async fn is_signed_in_with(pool: &sqlx::SqlitePool) -> crate::Result<bool> {
    let Some(credentials) = BlockiumCredentials::get(pool).await? else {
        return Ok(false);
    };

    Ok(credentials.expires > chrono::Utc::now())
}

/// Exchanges the loopback code for a bearer token and stores it.
pub async fn finish_login(code: &str) -> crate::Result<BlockiumCredentials> {
    let state = State::get().await?;
    let credentials =
        crate::state::blockium_auth::finish_login(code, &state.pool).await?;

    // A signed-in member must be able to press play right away, so the local
    // game profile is created here rather than behind another prompt.
    if let Err(error) = crate::state::blockium_auth::ensure_game_profile(
        &state.pool,
        &credentials.account,
    )
    .await
    {
        tracing::warn!("Failed to prepare the local game profile: {error}");
    }

    Ok(credentials)
}

/// Signs out of the Blockium account only.
pub async fn logout() -> crate::Result<()> {
    let state = State::get().await?;
    crate::state::blockium_auth::logout(&state.pool).await
}

/// The site's cape gallery for the signed-in member.
pub async fn list_capes() -> crate::Result<Vec<BlockiumCape>> {
    let state = State::get().await?;
    crate::state::blockium_auth::list_capes(&state.pool).await
}

/// Equips or clears the member's cape on the site.
pub async fn set_cape(cape_id: Option<i64>) -> crate::Result<()> {
    let state = State::get().await?;
    crate::state::blockium_auth::set_cape(&state.pool, cape_id).await
}

/// Raw PNG bytes for a cape texture.
pub async fn cape_texture(url: &str) -> crate::Result<Vec<u8>> {
    crate::state::blockium_auth::cape_texture(url).await
}
