/**
 * Collects the Windows build output into `apps/app/installer/` so the setup
 * executable can be handed out on its own.
 *
 * Usage from the repo root:
 *   pnpm app:installer
 */
import { copyFile, mkdir, readdir, rm, stat } from 'node:fs/promises'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const appDir = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const targetDir = join(appDir, '..', '..', 'target', 'release')
const bundleDir = join(targetDir, 'bundle', 'nsis')
const outDir = join(appDir, 'installer')

async function firstExisting(candidates) {
	for (const candidate of candidates) {
		try {
			await stat(candidate)
			return candidate
		} catch {
			// Try the next candidate path.
		}
	}
	return null
}

/**
 * Picks the most recently built NSIS setup program, preferring the `-setup.exe`
 * file Tauri produces over any other executable in the bundle directory.
 */
async function findSetup() {
	if (!(await firstExisting([bundleDir]))) return null

	const entries = await readdir(bundleDir)
	const executables = entries.filter((entry) => entry.toLowerCase().endsWith('.exe'))
	const setups = executables.filter((entry) => entry.toLowerCase().endsWith('-setup.exe'))
	const candidates = setups.length > 0 ? setups : executables

	let newest = null
	let newestTime = 0

	for (const entry of candidates) {
		const path = join(bundleDir, entry)
		const info = await stat(path)
		if (info.mtimeMs > newestTime) {
			newestTime = info.mtimeMs
			newest = path
		}
	}

	return newest
}

/**
 * Finds the plain executable build next to the bundle output. Tauri names it
 * after the product, but the crate name is used before bundling, so both are
 * accepted.
 */
async function findPortable() {
	if (!(await firstExisting([targetDir]))) return null

	const entries = await readdir(targetDir)
	const executables = entries.filter((entry) => entry.toLowerCase().endsWith('.exe'))
	const build = executables.find((entry) => entry.toLowerCase().startsWith('blockium launcher'))
	const fallback =
		build ?? executables.find((entry) => entry.toLowerCase().startsWith('theseus_gui'))

	if (fallback) return join(targetDir, fallback)

	return firstExisting([
		join(targetDir, 'blockium-launcher.exe'),
		join(targetDir, 'blockiumlauncher.exe'),
	])
}

async function main() {
	const setup = await findSetup()
	const portable = await findPortable()

	if (!setup && !portable) {
		console.error(
			'No Windows build found. Run `pnpm app:build:blockium` first, then run this again.',
		)
		process.exit(1)
	}

	await rm(outDir, { recursive: true, force: true })
	await mkdir(outDir, { recursive: true })

	const written = []

	if (setup) {
		await copyFile(setup, join(outDir, 'installer.exe'))
		written.push('installer.exe')
	}
	if (portable) {
		await copyFile(portable, join(outDir, 'Blockium Launcher.exe'))
		written.push('Blockium Launcher.exe')
	}

	console.log(`Wrote ${written.join(' and ')} to ${outDir}`)
}

main().catch((error) => {
	console.error(error)
	process.exit(1)
})
