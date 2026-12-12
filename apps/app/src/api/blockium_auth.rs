use std::{sync::Mutex, time::Duration};

use anyhow::Context;
use hyper::body::Incoming;
use hyper_util::rt::{TokioIo, TokioTimer};
use tauri::Manager;
use tauri::Runtime;
use tauri::plugin::TauriPlugin;
use tauri_plugin_opener::OpenerExt;
use theseus::ErrorKind;
use theseus::prelude::*;
use tokio::sync::oneshot;

use crate::api::Result;

const SITE_URL: &str = "https://blockium-web.pages.dev";
const MAX_CODE_LEN: usize = 512;

/// Cancels the in-flight sign-in listener.
static CANCEL: Mutex<Option<oneshot::Sender<()>>> = Mutex::new(None);
/// Outcome received from the browser, if any.
static RECEIVED: Mutex<Option<Reply>> = Mutex::new(None);

/// What the browser sent back to the loopback listener.
enum Reply {
    /// A one-time code to exchange for a bearer token.
    Code(String),
    /// The browser ended the sign-in without a code.
    Failed(String),
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    tauri::plugin::Builder::<R>::new("blockium-auth")
        .invoke_handler(tauri::generate_handler![
            login,
            blockium_logout,
            blockium_get,
            signed_in,
            list_capes,
            set_cape,
            cape_texture,
            cancel_login,
        ])
        .build()
}

#[tauri::command]
pub async fn login<R: Runtime>(
    app: tauri::AppHandle<R>,
) -> Result<BlockiumCredentials> {
    let listener = tcp_listen_any_loopback()
        .await
        .context("failed to open the Blockium sign-in listener")?;
    let port = listener
        .local_addr()
        .context("failed to read the Blockium sign-in address")?
        .port();

    let (cancel_tx, cancel_rx) = oneshot::channel();
    *CANCEL.lock().unwrap() = Some(cancel_tx);
    *RECEIVED.lock().unwrap() = None;

    let login_url = format!("{SITE_URL}/api/auth/login?port={port}");
    if let Err(error) = app.opener().open_url(login_url, None::<&str>) {
        clear_login_state();
        return Err(error.into());
    }

    let cancelled = wait_for_reply(listener, cancel_rx).await?;
    let reply = RECEIVED.lock().unwrap().take();
    clear_login_state();

    if let Some(window) = app.get_window("main") {
        let _ = window.set_focus();
    }

    if cancelled {
        return Err(ErrorKind::LoginCanceled.into());
    }

    match reply {
        Some(Reply::Code(code)) => {
            Ok(blockium_auth::finish_login(&code).await?)
        }
        Some(Reply::Failed(reason)) => Err(failure(&reason).into()),
        None => Err(ErrorKind::LoginCanceled.into()),
    }
}

/// Turns a browser-side reason into the error the launcher shows.
fn failure(reason: &str) -> ErrorKind {
    match reason {
        "banned" => ErrorKind::InputError(
            "Bu Discord hesabı Blockium'dan yasaklanmış.".to_string(),
        ),
        "unconfigured" => ErrorKind::InputError(
            "Sunucuda Discord girişi yapılandırılmamış.".to_string(),
        ),
        "cancelled" => ErrorKind::LoginCanceled,
        // The site finished but Discord rejected or dropped the flow; these are
        // not the user cancelling, so they get a retryable message.
        "state" | "token" | "profile" => ErrorKind::InputError(
            "Blockium girişi tamamlanamadı. Launcher'dan yeniden dene."
                .to_string(),
        ),
        other => ErrorKind::InputError(format!(
            "Blockium girişi tamamlanamadı ({other}). Launcher'dan yeniden dene."
        )),
    }
}

/// Tauri command names are crate-wide, so the Blockium variants are prefixed to
/// avoid colliding with the Modrinth account commands in `api::mr_auth`.
#[tauri::command]
pub async fn blockium_logout() -> Result<()> {
    Ok(blockium_auth::logout().await?)
}

/// Whether a saved account exists, answered from the local database only.
#[tauri::command]
pub async fn signed_in() -> Result<bool> {
    Ok(blockium_auth::is_signed_in().await?)
}

#[tauri::command]
pub async fn blockium_get() -> Result<Option<BlockiumCredentials>> {
    Ok(blockium_auth::get().await?)
}

#[tauri::command]
pub async fn list_capes() -> Result<Vec<BlockiumCape>> {
    Ok(blockium_auth::list_capes().await?)
}

#[tauri::command]
pub async fn set_cape(cape_id: Option<i64>) -> Result<()> {
    Ok(blockium_auth::set_cape(cape_id).await?)
}

#[tauri::command]
pub async fn cape_texture(url: String) -> Result<Vec<u8>> {
    Ok(blockium_auth::cape_texture(&url).await?)
}

#[tauri::command]
pub fn cancel_login() {
    if let Some(tx) = CANCEL.lock().unwrap().take() {
        tx.send(()).ok();
    }
}

fn clear_login_state() {
    CANCEL.lock().unwrap().take();
    *RECEIVED.lock().unwrap() = None;
}

/// Serves the browser callback until a result arrives or the sign-in is cancelled.
async fn wait_for_reply(
    listener: tokio::net::TcpListener,
    mut cancel_rx: oneshot::Receiver<()>,
) -> Result<bool> {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(600);

    loop {
        if RECEIVED.lock().unwrap().is_some() {
            return Ok(false);
        }

        let client = tokio::select! {
            biased;
            _ = &mut cancel_rx => return Ok(true),
            _ = tokio::time::sleep_until(deadline) => return Ok(true),
            accepted = listener.accept() => match accepted {
                Ok((socket, _)) => socket,
                Err(error) => {
                    tracing::warn!("Blockium sign-in listener accept failed: {error}");
                    continue;
                }
            },
        };

        let _ = hyper::server::conn::http1::Builder::new()
            .keep_alive(false)
            .header_read_timeout(Duration::from_secs(5))
            .timer(TokioTimer::new())
            .auto_date_header(false)
            .serve_connection(
                TokioIo::new(client),
                hyper::service::service_fn(handle_reply),
            )
            .await;
    }
}

async fn handle_reply(
    request: hyper::Request<Incoming>,
) -> std::result::Result<hyper::Response<String>, hyper::http::Error> {
    if request.method() != hyper::Method::GET {
        return page(
            hyper::StatusCode::METHOD_NOT_ALLOWED,
            "Yöntem desteklenmiyor",
            "Launcher'dan yeniden dene.",
        );
    }

    if request.uri().path() != "/callback" {
        return page(
            hyper::StatusCode::NOT_FOUND,
            "Sayfa bulunamadı",
            "Launcher'dan yeniden dene.",
        );
    }

    let mut code = None;
    let mut status = None;
    for (key, value) in url::form_urlencoded::parse(
        request.uri().query().unwrap_or("").as_bytes(),
    ) {
        match key.as_ref() {
            "code" if value.len() <= MAX_CODE_LEN && !value.is_empty() => {
                code = Some(value.into_owned());
            }
            "status" => status = Some(value.into_owned()),
            _ => {}
        }
    }

    if let Some(code) = code {
        *RECEIVED.lock().unwrap() = Some(Reply::Code(code));
        return page(
            hyper::StatusCode::OK,
            "Blockium'a giriş yapıldı",
            "Launcher'a dönebilirsin. Bu pencereyi kapatabilirsin.",
        );
    }

    let Some(status) = status else {
        return page(
            hyper::StatusCode::BAD_REQUEST,
            "Giriş kodu gelmedi",
            "Launcher'dan yeniden dene.",
        );
    };

    let response = match status.as_str() {
        "cancelled" => page(
            hyper::StatusCode::OK,
            "Giriş iptal edildi",
            "Launcher'dan yeniden deneyebilirsin.",
        ),
        "banned" => page(
            hyper::StatusCode::FORBIDDEN,
            "Bu hesap yasaklı",
            "Bu Discord hesabı Blockium'dan yasaklanmış.",
        ),
        "unconfigured" => page(
            hyper::StatusCode::SERVICE_UNAVAILABLE,
            "Giriş şu an kullanılamıyor",
            "Sunucuda Discord ayarları eksik. Daha sonra yeniden dene.",
        ),
        "state" | "token" | "profile" => page(
            hyper::StatusCode::BAD_REQUEST,
            "Giriş tamamlanamadı",
            "Discord girişi tamamlanmadı. Launcher'dan yeniden dene.",
        ),
        other => page(
            hyper::StatusCode::BAD_REQUEST,
            "Giriş tamamlanamadı",
            &format!("Launcher'dan yeniden dene. ({other})"),
        ),
    };

    *RECEIVED.lock().unwrap() = Some(Reply::Failed(status));
    response
}

fn page(
    status: hyper::StatusCode,
    title: &str,
    message: &str,
) -> std::result::Result<hyper::Response<String>, hyper::http::Error> {
    let body = format!(
        "<!doctype html><html lang=\"tr\"><head><meta charset=\"utf-8\">\
         <title>{title}</title><style>body{{margin:0;min-height:100vh;display:flex;\
         align-items:center;justify-content:center;background:#111114;color:#e8e8ee;\
         font-family:system-ui,sans-serif}}.card{{max-width:26rem;padding:2rem;\
         border:1px solid #2a2a33;border-radius:14px;background:#16161b}}h1{{margin:0 0 \
         .6rem;font-size:1.3rem}}p{{margin:0;color:#a5a5b4;line-height:1.5}}</style>\
         </head><body><div class=\"card\"><h1>{title}</h1><p>{message}</p></div></body></html>"
    );

    hyper::Response::builder()
        .status(status)
        .header("Content-Type", "text/html;charset=utf-8")
        .header("Cache-Control", "no-store")
        .body(body)
}
