import { invoke } from '@tauri-apps/api/core'

/** Base URL of the Blockium website, which owns the account pages. */
export const SITE_URL = 'https://blockium-web.pages.dev'

/** The Blockium account stored by the launcher. */
export interface BlockiumAccount {
	id: string
	username: string
	global_name: string | null
	avatar_url: string | null
	admin: boolean
	banned: boolean
	created_at: number | null
}

export interface BlockiumCredentials {
	token: string
	expires: string
	account: BlockiumAccount
}

export interface BlockiumCape {
	id: number
	name: string
	url: string
	equipped: boolean
	/** Texture pixel size and the visible region inside it. */
	width?: number
	height?: number
	crop?: { x: number; y: number; w: number; h: number }
}

/** Opens the browser sign-in and resolves once the loopback handoff completes. */
export function login(): Promise<BlockiumCredentials> {
	return invoke('plugin:blockium-auth|login')
}

export function cancelLogin(): Promise<void> {
	return invoke('plugin:blockium-auth|cancel_login')
}

export function get(): Promise<BlockiumCredentials | null> {
	return invoke('plugin:blockium-auth|blockium_get')
}

/** Local-only check: is a saved, unexpired account present? */
export function signedIn(): Promise<boolean> {
	return invoke('plugin:blockium-auth|signed_in')
}

export function logout(): Promise<void> {
	return invoke('plugin:blockium-auth|blockium_logout')
}

export function listCapes(): Promise<BlockiumCape[]> {
	return invoke('plugin:blockium-auth|list_capes')
}

export function setCape(capeId: number | null): Promise<void> {
	return invoke('plugin:blockium-auth|set_cape', { capeId })
}

/** Raw PNG bytes, returned as a byte array. */
export function capeTexture(url: string): Promise<number[]> {
	return invoke('plugin:blockium-auth|cape_texture', { url })
}

export const DISCORD_INVITE = 'https://discord.gg/pzB6xfGWMA'
