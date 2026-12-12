import { invoke } from '@tauri-apps/api/core'

/** Launcher sidebar'ındaki tek bir haber. */
export interface LauncherNews {
	id: number
	title: string
	body: string
	badge: string | null
	createdAt: number
}

/** "Oynayabileceğin sunucular" listesindeki tek bir sunucu. */
export interface LauncherServer {
	id: number
	name: string
	address: string
	description: string | null
	iconUrl: string | null
	tag: string | null
	createdAt: number
}

/** Panelden yayınlanan haberler; site erişilemezse boş liste döner. */
export function launcherNews(): Promise<LauncherNews[]> {
	return invoke('plugin:blockium-content|launcher_news')
}

/** Panelden yayınlanan sunucular; site erişilemezse boş liste döner. */
export function launcherServers(): Promise<LauncherServer[]> {
	return invoke('plugin:blockium-content|launcher_servers')
}
