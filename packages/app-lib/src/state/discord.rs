use std::sync::{Arc, atomic::AtomicBool};

use discord_rich_presence::{
    DiscordIpc, DiscordIpcClient,
    activity::{Activity, Assets},
};
use sqlx::SqlitePool;
use tokio::sync::RwLock;

use crate::state::{ModLoader, ProcessManager};

/// Discord application ID used for Blockium Launcher rich presence.
const DISCORD_APPLICATION_ID: &str = "1577945413674336258";

/// Activity text shown while no instance is running.
const IDLE_ACTIVITY: &str = "Ana Menüde";

pub struct DiscordGuard {
    client: Arc<RwLock<DiscordIpcClient>>,
    connected: Arc<AtomicBool>,
}

impl DiscordGuard {
    /// Initialize discord IPC client, and attempt to connect to it
    /// If it fails, it will still return a DiscordGuard, but the client will be unconnected
    pub fn init() -> crate::Result<DiscordGuard> {
        let dipc = DiscordIpcClient::new(DISCORD_APPLICATION_ID);

        Ok(DiscordGuard {
            client: Arc::new(RwLock::new(dipc)),
            connected: Arc::new(AtomicBool::new(false)),
        })
    }

    /// If the client failed connecting during init(), this will check for connection and attempt to reconnect
    /// This MUST be called first in any client method that requires a connection, because those can PANIC if the client is not connected
    /// (No connection is different than a failed connection, the latter will not panic and can be retried)
    pub async fn retry_if_not_ready(&self) -> bool {
        let mut client = self.client.write().await;
        if !self.connected.load(std::sync::atomic::Ordering::Relaxed) {
            if client.connect().is_ok() {
                self.connected
                    .store(true, std::sync::atomic::Ordering::Relaxed);
                return true;
            }
            return false;
        }
        true
    }

    /// Set the activity to the given message
    /// First checks if discord is disabled, and if so, clear the activity instead
    pub async fn set_activity(
        &self,
        msg: &str,
        reconnect_if_fail: bool,
        pool: &SqlitePool,
    ) -> crate::Result<()> {
        // Check if discord is disabled, and if so, clear the activity instead
        let settings = crate::state::Settings::get(pool).await?;
        if !settings.discord_rpc {
            Ok(self.clear_activity(true).await?)
        } else {
            Ok(self.force_set_activity(msg, reconnect_if_fail).await?)
        }
    }

    /// Sets the activity message and an optional details line.
    pub async fn set_activity_with_details(
        &self,
        msg: &str,
        details: Option<&str>,
        reconnect_if_fail: bool,
        pool: &SqlitePool,
    ) -> crate::Result<()> {
        let settings = crate::state::Settings::get(pool).await?;
        if !settings.discord_rpc {
            Ok(self.clear_activity(true).await?)
        } else {
            Ok(self
                .force_set_activity_with_details(
                    msg,
                    details,
                    reconnect_if_fail,
                )
                .await?)
        }
    }

    /// Sets the activity to the given message, regardless of if discord is disabled or offline
    /// Should not be used except for in the above method, or if it is already known that discord is enabled (specifically for state initialization) and we are connected to the internet
    pub async fn force_set_activity(
        &self,
        msg: &str,
        reconnect_if_fail: bool,
    ) -> crate::Result<()> {
        self.force_set_activity_with_details(msg, None, reconnect_if_fail)
            .await
    }

    async fn force_set_activity_with_details(
        &self,
        msg: &str,
        details: Option<&str>,
        reconnect_if_fail: bool,
    ) -> crate::Result<()> {
        // Attempt to connect if not connected. Do not continue if it fails, as the client.set_activity can panic if it never was connected
        if !self.retry_if_not_ready().await {
            return Ok(());
        }

        let mut activity = Activity::new().state(msg);
        if let Some(details) = details {
            activity = activity.details(details);
        }
        let activity = activity.assets(
            Assets::new()
                .large_image("blockium_simple")
                .large_text("Blockium Launcher"),
        );

        // Attempt to set the activity
        // If the existing connection fails, attempt to reconnect and try again
        let mut client: tokio::sync::RwLockWriteGuard<'_, DiscordIpcClient> =
            self.client.write().await;
        let res = client.set_activity(activity.clone());

        if reconnect_if_fail {
            if let Err(_e) = res {
                client.reconnect()?;
                return Ok(client.set_activity(activity)?); // try again, but don't reconnect if it fails again
            }
        } else {
            res?;
        }

        Ok(())
    }

    /// Clear the activity entirely ('disabling' the RPC until the next set_activity)
    pub async fn clear_activity(
        &self,
        reconnect_if_fail: bool,
    ) -> crate::Result<()> {
        // Attempt to connect if not connected. Do not continue if it fails, as the client.clear_activity can panic if it never was connected
        if !self.retry_if_not_ready().await {
            return Ok(());
        }

        // Attempt to clear the activity
        // If the existing connection fails, attempt to reconnect and try again
        let mut client = self.client.write().await;
        let res = client.clear_activity();

        if reconnect_if_fail {
            if res.is_err() {
                client.reconnect()?;
                return Ok(client.clear_activity()?); // try again, but don't reconnect if it fails again
            }
        } else {
            res?;
        }
        Ok(())
    }

    /// Clear the activity, but if there is a running profile, set the activity to that instead
    pub async fn clear_to_default(
        &self,
        reconnect_if_fail: bool,
        pool: &SqlitePool,
        process_manager: &ProcessManager,
    ) -> crate::Result<()> {
        let settings = crate::state::Settings::get(pool).await?;
        if !settings.discord_rpc {
            println!("Discord is disabled, clearing activity");
            return self.clear_activity(true).await;
        }

        let running_instances = process_manager.get_all();
        if let Some(existing_child) = running_instances.first() {
            let (state, details) = instance_presence(
                pool,
                &existing_child.instance_id,
                &existing_child.instance_name,
            )
            .await;
            self.set_activity_with_details(
                &state,
                details.as_deref(),
                reconnect_if_fail,
                pool,
            )
            .await?;
        } else {
            self.set_activity(IDLE_ACTIVITY, reconnect_if_fail, pool)
                .await?;
        }
        Ok(())
    }
}

/// Builds the in-game activity text for an instance: the Minecraft version and
/// loader on one line, and the modpack or instance name on the other.
pub async fn instance_presence(
    pool: &SqlitePool,
    instance_id: &str,
    instance_name: &str,
) -> (String, Option<String>) {
    let Ok(Some(metadata)) =
        crate::state::instances::adapters::sqlite::instance_rows::get_instance_metadata_by_id(
            instance_id,
            pool,
        )
        .await
    else {
        return (instance_name.to_string(), None);
    };

    let content_set = &metadata.applied_content_set;
    let loader = match content_set.loader {
        ModLoader::Vanilla => None,
        ModLoader::Forge => Some("Forge"),
        ModLoader::Fabric => Some("Fabric"),
        ModLoader::Quilt => Some("Quilt"),
        ModLoader::NeoForge => Some("NeoForge"),
    };

    let mut state = content_set.game_version.clone();
    if let Some(loader) = loader {
        state.push_str(" • ");
        state.push_str(loader);
        if let Some(loader_version) = &content_set.loader_version {
            state.push(' ');
            state.push_str(loader_version);
        }
    }

    (state, Some(instance_name.to_string()))
}
