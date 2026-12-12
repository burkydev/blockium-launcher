import { getLatestMatchingInstallVersion } from '@modrinth/ui'
import { fetch as tauriFetch } from '@tauri-apps/plugin-http'

import { config } from '@/config'
import { get_version_many } from '@/helpers/cache.js'
import type { InstanceLoader } from '@/helpers/types'
import { install_project_with_dependencies } from '@/helpers/instance'

/**
 * Kurulum sihirbazındaki "temel optimizasyon" paketi.
 *
 * Modrinth slug'ları kullanılır; her mod için yalnızca kurulumun Minecraft
 * sürümüne ve mod yükleyicisine uyan sürüm seçilir. Uygun sürüm yoksa mod
 * atlanır, böylece oyun bozulmaz.
 */
export const OPTIMIZATION_MOD_SLUGS = [
	'sodium',
	'lithium',
	'ferrite-core',
	'immediatelyfast',
	'entityculling',
	'modernfix',
	'c2me-fabric',
	'krypton',
	'noisium',
	'moreculling',
] as const

export interface OptimizationModReport {
	installed: string[]
	skipped: string[]
}

const LOADER_ALIASES: Record<Exclude<InstanceLoader, 'vanilla'>, string[]> = {
	fabric: ['fabric'],
	quilt: ['quilt', 'fabric'],
	forge: ['forge'],
	neoforge: ['neoforge', 'forge'],
}

interface ApiProject {
	id: string
	slug?: string
	title: string
	versions: string[]
}

async function fetchProject(slug: string): Promise<ApiProject | null> {
	try {
		const response = await tauriFetch(`${config.labrinthBaseUrl}/v2/project/${slug}`, {
			headers: { Accept: 'application/json' },
		})
		if (!response.ok) return null
		const body = (await response.json()) as ApiProject
		return body?.id ? body : null
	} catch {
		return null
	}
}

async function loadVersions(project: ApiProject) {
	try {
		const cached = await get_version_many(project.versions, 'must_revalidate')
		if (Array.isArray(cached) && cached.length) return cached
	} catch {
		// önbellek başarısızsa aşağıdaki doğrudan istek denenir
	}
	try {
		const response = await tauriFetch(
			`${config.labrinthBaseUrl}/v2/project/${project.id}/version`,
			{ headers: { Accept: 'application/json' } },
		)
		if (!response.ok) return []
		return (await response.json()) as unknown[]
	} catch {
		return []
	}
}

/**
 * Uygun mod sürümlerini kurar. Hatalar tek tek yutulur; hiçbir durumda
 * kurulum akışını durdurmaz.
 */
export async function installOptimizationMods(
	instanceId: string,
	loader: InstanceLoader,
	gameVersion: string,
	onProgress?: (text: string) => void,
): Promise<OptimizationModReport> {
	const report: OptimizationModReport = { installed: [], skipped: [] }
	const loaders = loader === 'vanilla' ? [] : (LOADER_ALIASES[loader] ?? [loader])
	if (!loaders.length) return report

	const total = OPTIMIZATION_MOD_SLUGS.length
	for (const [index, slug] of OPTIMIZATION_MOD_SLUGS.entries()) {
		onProgress?.(`${index + 1}/${total} · ${slug}`)
		try {
			const project = await fetchProject(slug)
			if (!project) {
				report.skipped.push(slug)
				continue
			}
			const versions = await loadVersions(project)
			// eslint-disable-next-line @typescript-eslint/no-explicit-any
			const match = getLatestMatchingInstallVersion(versions as any, {
				gameVersions: [gameVersion],
				loaders,
			})
			if (!match?.id) {
				report.skipped.push(slug)
				continue
			}
			await install_project_with_dependencies(instanceId, {
				project_id: project.id,
				version_id: match.id,
				content_type: 'mod',
				selected: { game_versions: [gameVersion], loaders },
			})
			report.installed.push(slug)
		} catch {
			report.skipped.push(slug)
		}
	}
	return report
}
