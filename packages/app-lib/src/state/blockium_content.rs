//! Panelden yönetilen launcher içeriği: sidebar haberleri ve sunucu listesi.
//!
//! İçerik sitede tutulur; launcher yalnızca okur. Ağ hatasında boş liste
//! döneriz ki launcher açılışı içerik yüzünden aksamasın.

use reqwest::StatusCode;
use serde::{Deserialize, Serialize};

use crate::util::fetch::REQWEST_CLIENT;

const SITE_URL: &str = "https://blockium-web.pages.dev";
const NEWS_PATH: &str = "/api/launcher/news";
const SERVERS_PATH: &str = "/api/launcher/servers";

/// Launcher sidebar'ında görünen tek bir haber.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LauncherNews {
    pub id: i64,
    pub title: String,
    pub body: String,
    pub badge: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: i64,
}

/// "Oynayabileceğin sunucular" listesindeki tek bir sunucu.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LauncherServer {
    pub id: i64,
    pub name: String,
    pub address: String,
    pub description: Option<String>,
    #[serde(rename = "iconUrl")]
    pub icon_url: Option<String>,
    pub tag: Option<String>,
    /// true ise bu sunucu "oyun içi sponsor"dur: her kurulumun servers.dat
    /// dosyasına yazılır ve oyuncu tarafından silinemez.
    #[serde(default)]
    pub ingame: bool,
    #[serde(rename = "createdAt")]
    pub created_at: i64,
}

#[derive(Deserialize)]
struct NewsResponse {
    #[serde(default)]
    news: Vec<LauncherNews>,
}

#[derive(Deserialize)]
struct ServersResponse {
    #[serde(default)]
    servers: Vec<LauncherServer>,
}

/// Yayındaki son haberler. Siteye ulaşılamazsa boş liste döner.
pub async fn news() -> crate::Result<Vec<LauncherNews>> {
    let response = REQWEST_CLIENT
        .get(format!("{SITE_URL}{NEWS_PATH}"))
        .send()
        .await;

    let Ok(response) = response else {
        return Ok(Vec::new());
    };

    if !response.status().is_success() {
        return Ok(Vec::new());
    }

    Ok(response
        .json::<NewsResponse>()
        .await
        .map(|body| body.news)
        .unwrap_or_default())
}

/// Yayındaki sunucular. Siteye ulaşılamazsa boş liste döner.
pub async fn servers() -> crate::Result<Vec<LauncherServer>> {
    let response = REQWEST_CLIENT
        .get(format!("{SITE_URL}{SERVERS_PATH}"))
        .send()
        .await;

    let Ok(response) = response else {
        return Ok(Vec::new());
    };

    if response.status() == StatusCode::OK {
        Ok(response
            .json::<ServersResponse>()
            .await
            .map(|body| body.servers)
            .unwrap_or_default())
    } else {
        Ok(Vec::new())
    }
}

/// Oyun içine yazılacak sponsor sunucu (ad + adres).
#[derive(Clone, Debug)]
pub struct IngameServer {
    pub name: String,
    pub address: String,
}

type IngameCache = Option<(std::time::Instant, Vec<IngameServer>)>;

static INGAME_CACHE: std::sync::OnceLock<tokio::sync::Mutex<IngameCache>> =
    std::sync::OnceLock::new();

const INGAME_TTL: std::time::Duration = std::time::Duration::from_secs(600);

/// Oyun içi listeye eklenecek sponsor sunucular. Sonuç 10 dakika önbelleğe
/// alınır; site erişilemezse son bilinen liste kullanılır.
pub async fn ingame_servers() -> Vec<IngameServer> {
    let cache = INGAME_CACHE.get_or_init(|| tokio::sync::Mutex::new(None));

    {
        let guard = cache.lock().await;
        if let Some((fetched_at, list)) = guard.as_ref()
            && fetched_at.elapsed() < INGAME_TTL
        {
            return list.clone();
        }
    }

    let fetched = servers()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|server| server.ingame && !server.address.trim().is_empty())
        .map(|server| IngameServer {
            name: server.name,
            address: server.address,
        })
        .collect::<Vec<_>>();

    let mut guard = cache.lock().await;
    if fetched.is_empty() {
        return guard
            .as_ref()
            .map(|(_, list)| list.clone())
            .unwrap_or_default();
    }
    *guard = Some((std::time::Instant::now(), fetched.clone()));
    fetched
}
