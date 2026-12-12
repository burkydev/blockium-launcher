/**
 * All theseus API calls return serialized values (both return values and errors);
 * So, for example, addDefaultInstance creates a blank instance object, where the Rust struct is serialized,
 *  and deserialized into a usable JS object.
 */
import { invoke } from '@tauri-apps/api/core'

/**
 * Check if the Mojang session servers are reachable, throwing an exception if
 * not reachable. Offline accounts do not require them.
 */
export async function check_reachable() {
	await invoke('plugin:auth|check_reachable')
}

/**
 * Creates (or selects) a local offline account with the given nickname and
 * makes it the active account. No Microsoft or Mojang sign-in is involved.
 *
 * @param {string} name
 * @returns {Promise<Credential>}
 */
export async function create_offline_account(name) {
	return await invoke('plugin:auth|create_offline_account', { name })
}

/**
 * Retrieves the default user
 * @return {Promise<UUID | undefined>}
 */
export async function get_default_user() {
	return await invoke('plugin:auth|get_default_user')
}

/**
 * Updates the default user
 * @param {UUID} user
 */
export async function set_default_user(user) {
	return await invoke('plugin:auth|set_default_user', { user })
}

/**
 * Remove a user account from the database
 * @param {UUID} user
 */
export async function remove_user(user) {
	return await invoke('plugin:auth|remove_user', { user })
}

/**
 * Returns a list of users
 * @returns {Promise<Credential[]>}
 */
export async function users() {
	return await invoke('plugin:auth|get_users')
}
