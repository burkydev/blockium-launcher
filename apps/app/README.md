<picture>
	<source media="(prefers-color-scheme: light)" srcset="../../.github/assets/app_cover_light.png">
	<img alt="Modrinth App Cover" src="../../.github/assets/app_cover.png">
</picture>

## Modrinth App

The Modrinth App is a desktop application for managing your Minecraft mods. It is built with [Tauri](https://tauri.app/) and [Vue](https://vuejs.org/).

If you're not a developer and you've stumbled upon this repository, you can download the latest release of the app from the [Modrinth website](https://modrinth.com/app).

## Development

### Pre-requisites

Before you begin, ensure you have the following installed on your machine:

- [Node.js](https://nodejs.org/en/)
- [pnpm](https://pnpm.io/)
- [Rust](https://www.rust-lang.org/tools/install)
- [Tauri](https://v2.tauri.app/start/prerequisites/)

### Setup

Follow these steps to set up your development environment:

```bash
pnpm install
pnpm app:dev
```

You should now have a development build of the app running with hot-reloading enabled. Any changes you make to the code will automatically refresh the app.

### Building the standalone Windows installer

The Blockium Launcher build uses its own Tauri config (`tauri.blockium.conf.json`) so the setup executable works on its own, without the Modrinth updater.

```bash
pnpm install
pnpm app:installer
```

That command builds the app and then copies the bundle into `apps/app/installer/`:

- `installer.exe` — the setup program you can send to someone and run by itself
- `Blockium Launcher.exe` — the portable build, if one was produced

If the build already finished and you only want to re-collect the files, run `pnpm --filter @modrinth/app installer:collect`.

