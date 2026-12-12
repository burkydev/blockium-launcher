#![recursion_limit = "256"]
#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use enumset::EnumSet;
use theseus::prelude::*;
use theseus::worlds::get_recent_worlds;

// A simple Rust implementation of offline account creation.
// Blockium Launcher plays offline: the user only picks a nickname.
pub async fn authenticate_run() -> theseus::Result<Credentials> {
    println!("Enter the player name to use offline: ");
    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .expect("error: unable to read user input");

    let name = input.trim();
    let credentials = minecraft_auth::create_offline_account(name).await?;

    println!("Logged in offline as {}.", credentials.offline_profile.name);
    Ok(credentials)
}

#[tokio::main]
async fn main() -> theseus::Result<()> {
    println!("Starting.");

    theseus::install_crypto_provider();
    let _log_guard = theseus::start_logger("ModrinthApp");

    // Initialize state
    State::init("ModrinthApp".to_owned()).await?;

    let worlds = get_recent_worlds(4, EnumSet::all()).await?;
    for world in worlds {
        println!(
            "World: {:?}/{:?} played at {:?}: {:#?}",
            world.instance_id,
            world.world.name,
            world.world.last_played,
            world.world.details
        );
    }

    Ok(())
}
