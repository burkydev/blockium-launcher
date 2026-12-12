//! Blockium account (Discord) session for the launcher.
//!
//! The website owns Discord OAuth. The launcher opens
//! `https://blockium-web.pages.dev/api/auth/login?port=<loopback>` in the
//! browser, the site sends a single-use code back to the loopback listener,
//! and the launcher trades that code for a bearer token it stores locally.
//!
//! Only the token is persisted; the Discord profile is cached next to it so the
//! account panel can render before the first network round trip.

use chrono::{DateTime, Duration, Utc};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::{Row, SqlitePool};

use crate::util::fetch::REQWEST_CLIENT;

/// Base URL of the Blockium site, which hosts the account API.
pub const SITE_URL: &str = "https://blockium-web.pages.dev";

const TOKEN_PATH: &str = "/api/launcher/token";
const ME_PATH: &str = "/api/launcher/me";
const CAPES_PATH: &str = "/api/capes";

/// The signed-in Blockium account.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BlockiumAccount {
    /// Discord snowflake.
    pub id: String,
    pub username: String,
    pub global_name: Option<String>,
    pub avatar_url: Option<String>,
    pub admin: bool,
    pub banned: bool,
    pub created_at: Option<i64>,
}

/// Stored credentials: the bearer token plus the last known profile.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BlockiumCredentials {
    pub token: String,
    pub expires: DateTime<Utc>,
    pub account: BlockiumAccount,
}

#[derive(Deserialize)]
struct TokenResponse {
    token: String,
    #[serde(rename = "expiresAt")]
    expires_at: i64,
    user: AccountResponse,
}

#[derive(Deserialize)]
struct AccountResponse {
    id: String,
    username: String,
    #[serde(rename = "globalName")]
    global_name: Option<String>,
    #[serde(rename = "avatarUrl")]
    avatar_url: Option<String>,
    #[serde(default)]
    admin: bool,
    #[serde(default)]
    banned: bool,
    #[serde(rename = "createdAt")]
    created_at: Option<i64>,
}

impl From<AccountResponse> for BlockiumAccount {
    fn from(value: AccountResponse) -> Self {
        Self {
            id: value.id,
            username: value.username,
            global_name: value.global_name,
            avatar_url: value.avatar_url,
            admin: value.admin,
            banned: value.banned,
            created_at: value.created_at,
        }
    }
}

#[derive(Deserialize)]
struct MeResponse {
    user: Option<AccountResponse>,
}

impl BlockiumCredentials {
    /// The saved Blockium account, if any.
    pub async fn get(
        exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite>,
    ) -> crate::Result<Option<Self>> {
        let row = sqlx::query(
            "SELECT token, expires, account FROM blockium_account WHERE id = 1",
        )
        .fetch_optional(exec)
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };

        let account = serde_json::from_str(row.try_get::<&str, _>("account")?)?;
        let expires: i64 = row.try_get("expires")?;

        Ok(Some(Self {
            token: row.try_get("token")?,
            expires: DateTime::from_timestamp(expires, 0)
                .unwrap_or_else(Utc::now),
            account,
        }))
    }

    async fn store(
        &self,
        exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite>,
    ) -> crate::Result<()> {
        sqlx::query(
            "INSERT INTO blockium_account (id, token, expires, account, updated_at)
             VALUES (1, ?, ?, ?, unixepoch())
             ON CONFLICT(id) DO UPDATE SET
                 token = excluded.token,
                 expires = excluded.expires,
                 account = excluded.account,
                 updated_at = excluded.updated_at",
        )
        .bind(&self.token)
        .bind(self.expires.timestamp())
        .bind(serde_json::to_string(&self.account)?)
        .execute(exec)
        .await?;

        Ok(())
    }
}

/// Forgets the saved account. Local Minecraft accounts are untouched.
pub async fn logout(
    exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite>,
) -> crate::Result<()> {
    sqlx::query("DELETE FROM blockium_account")
        .execute(exec)
        .await?;
    Ok(())
}

/// Exchanges the one-time code the website handed to the loopback listener for
/// a bearer token, and saves it.
pub async fn finish_login(
    code: &str,
    exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite> + Copy,
) -> crate::Result<BlockiumCredentials> {
    let response = REQWEST_CLIENT
        .post(format!("{SITE_URL}{TOKEN_PATH}"))
        .json(&serde_json::json!({ "code": code }))
        .send()
        .await?;

    if response.status() == StatusCode::FORBIDDEN {
        // Site kapıyı farklı nedenlerle kapatabilir; hangisi olduğunu göster.
        let body = response.json::<serde_json::Value>().await.ok();
        let code = body
            .as_ref()
            .and_then(|value| value.get("code"))
            .and_then(|value| value.as_str())
            .unwrap_or_default();
        let message = body
            .as_ref()
            .and_then(|value| value.get("message"))
            .and_then(|value| value.as_str())
            .map(str::to_string);

        return Err(match code {
            "banned" => crate::ErrorKind::InputError(
                "Bu Discord hesabı Blockium'dan yasaklanmış.".to_string(),
            ),
            _ => crate::ErrorKind::InputError(message.unwrap_or_else(|| {
                "Launcher girişi tamamlanamadı. Siteden yeniden dene."
                    .to_string()
            })),
        }
        .into());
    }
    if !response.status().is_success() {
        return Err(crate::ErrorKind::InputError(
            "Launcher girişi tamamlanamadı. Siteden yeniden dene.".to_string(),
        )
        .into());
    }

    let body: TokenResponse = response.json().await?;
    let credentials = BlockiumCredentials {
        token: body.token,
        expires: DateTime::from_timestamp(body.expires_at, 0)
            .unwrap_or_else(|| Utc::now() + Duration::days(30)),
        account: body.user.into(),
    };

    credentials.store(exec).await?;

    Ok(credentials)
}

/// Ensures a local Minecraft profile exists so a signed-in member can launch,
/// deriving the nickname from their Discord name.
///
/// Blockium sign-in is Discord-only, so there is no Microsoft profile to fetch;
/// the game runs on a local offline profile named after the member.
pub async fn ensure_game_profile(
    pool: &SqlitePool,
    account: &BlockiumAccount,
) -> crate::Result<()> {
    if !has_local_game_profile(pool).await? {
        let source = account
            .global_name
            .as_deref()
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(&account.username);

        let mut name: String = source
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
            .take(16)
            .collect();

        if name.len() < 3 {
            // Discord names can be non-Latin, so fall back to a stable suffix
            // taken from the numeric id instead of the name.
            let digits = account
                .id
                .chars()
                .filter(|c| c.is_ascii_digit())
                .collect::<Vec<_>>();
            let suffix: String =
                digits[digits.len().saturating_sub(4)..].iter().collect();
            name = format!("player{suffix}");
        }

        crate::state::Credentials::create_offline(&name, pool).await?;
    }

    Ok(())
}

/// Whether any Minecraft profile is selected, checked without a network call.
pub async fn has_local_game_profile(pool: &SqlitePool) -> crate::Result<bool> {
    let row = sqlx::query("SELECT 1 FROM minecraft_users WHERE active = TRUE")
        .fetch_optional(pool)
        .await?;
    Ok(row.is_some())
}

/// Refreshes the cached profile from the site, keeping the stored token.
pub async fn refresh(
    pool: &SqlitePool,
) -> crate::Result<Option<BlockiumCredentials>> {
    let Some(mut credentials) = BlockiumCredentials::get(pool).await? else {
        return Ok(None);
    };

    if credentials.expires <= Utc::now() {
        logout(pool).await?;
        return Ok(None);
    }

    let Ok(response) = REQWEST_CLIENT
        .get(format!("{SITE_URL}{ME_PATH}"))
        .bearer_auth(&credentials.token)
        .send()
        .await
    else {
        // A network blip should not sign the user out; keep the cached profile.
        return Ok(Some(credentials));
    };

    if response.status() == StatusCode::UNAUTHORIZED {
        logout(pool).await?;
        return Ok(None);
    }

    let Ok(body) = response.json::<MeResponse>().await else {
        return Ok(Some(credentials));
    };

    match body.user {
        Some(user) => {
            credentials.account = user.into();
            credentials.store(pool).await?;
            Ok(Some(credentials))
        }
        None => {
            logout(pool).await?;
            Ok(None)
        }
    }
}

/// One cape from the site gallery.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BlockiumCape {
    pub id: i64,
    pub name: String,
    pub url: String,
    pub equipped: bool,
    /// Texture pixel size and the visible region inside it.
    #[serde(default = "default_cape_width")]
    pub width: u32,
    #[serde(default = "default_cape_height")]
    pub height: u32,
    #[serde(default)]
    pub crop: CapeCrop,
}

fn default_cape_width() -> u32 {
    64
}

fn default_cape_height() -> u32 {
    32
}

/// The region of a cape texture that is drawn, in texture pixels.
#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub struct CapeCrop {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Default for CapeCrop {
    fn default() -> Self {
        Self {
            x: 1.0,
            y: 1.0,
            w: 10.0,
            h: 16.0,
        }
    }
}

#[derive(Deserialize)]
struct CapeListResponse {
    #[serde(default)]
    capes: Vec<BlockiumCape>,
    #[serde(default, rename = "signedIn")]
    signed_in: bool,
}

/// The site's cape gallery, with the equipped cape flagged.
pub async fn list_capes(pool: &SqlitePool) -> crate::Result<Vec<BlockiumCape>> {
    let Some(credentials) = BlockiumCredentials::get(pool).await? else {
        return Ok(Vec::new());
    };

    let response = REQWEST_CLIENT
        .get(format!("{SITE_URL}{CAPES_PATH}"))
        .bearer_auth(&credentials.token)
        .send()
        .await?;

    if !response.status().is_success() {
        return Ok(Vec::new());
    }

    let body: CapeListResponse = response.json().await?;
    if !body.signed_in {
        return Ok(Vec::new());
    }

    Ok(body.capes)
}

/// Equips a cape, or clears it when `cape_id` is `None`.
pub async fn set_cape(
    pool: &SqlitePool,
    cape_id: Option<i64>,
) -> crate::Result<()> {
    let Some(credentials) = BlockiumCredentials::get(pool).await? else {
        return Err(crate::ErrorKind::NotLoggedIn.into());
    };

    let response = REQWEST_CLIENT
        .post(format!("{SITE_URL}{CAPES_PATH}"))
        .bearer_auth(&credentials.token)
        .json(&serde_json::json!({ "capeId": cape_id }))
        .send()
        .await?;

    if !response.status().is_success() {
        return Err(crate::ErrorKind::InputError(
            "Pelerin kaydedilemedi.".to_string(),
        )
        .into());
    }

    Ok(())
}

/// Downloads a cape texture so it can be previewed and cached locally.
pub async fn cape_texture(url: &str) -> crate::Result<Vec<u8>> {
    let response = REQWEST_CLIENT.get(url).send().await?;
    if !response.status().is_success() {
        return Err(crate::ErrorKind::InputError(
            "Pelerin görseli indirilemedi.".to_string(),
        )
        .into());
    }
    Ok(response.bytes().await?.to_vec())
}
