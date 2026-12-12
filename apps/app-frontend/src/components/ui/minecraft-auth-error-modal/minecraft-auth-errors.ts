export interface MinecraftAuthError {
	whatHappened: string
	stepsToFix: string[]
}

const networkError: MinecraftAuthError = {
	whatHappened:
		'Blockium Launcher could not connect to a Minecraft service it needs to download game files or check the version. This is usually caused by a local network, DNS, proxy, firewall, hosts file, VPN, or antivirus issue.',
	stepsToFix: [
		'Restart Blockium Launcher and try launching again',
		'Check that your internet connection is working',
		'Allow Blockium Launcher through your firewall, antivirus, proxy, VPN, and hosts file rules',
		'Try a different network or temporarily disable VPN/proxy software if you use one',
		'If routing or DNS is the issue, a service like Cloudflare WARP can sometimes help',
	],
}

export const minecraftAuthErrors: Record<string, MinecraftAuthError> = {
	minecraft_auth_network: networkError,
	minecraft_auth_connection_refused: networkError,
	minecraft_auth_service_unavailable: {
		whatHappened:
			"Minecraft's download or session service is returning a server error, so Blockium Launcher cannot finish preparing this instance right now.",
		stepsToFix: [
			'Wait a few minutes and try launching again',
			'Check <a href="https://support.xbox.com/xbox-live-status">Xbox Status</a> for current service issues',
			'Open the instance log from the logs tab to see which file failed to download',
			'If the service is healthy and this keeps happening, contact support with the debug information below',
		],
	},
	minecraft_auth_no_profile: {
		whatHappened:
			'Blockium Launcher could not resolve a player profile for this instance. Offline accounts use a local profile, so this usually means the saved account data is stale.',
		stepsToFix: [
			'Open the sidebar and choose a player name again',
			'Restart Blockium Launcher',
			'Try launching the instance again',
		],
	},
}
