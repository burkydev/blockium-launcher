<template>
	<div class="ghostbyte-watermark">
		<button class="watermark-link" type="button" @click="openDiscord">
			<span class="ghostbyte-main">Developement By Xploit, oxygen</span>
		</button>
	</div>
</template>

<script setup lang="ts">
import { openUrl } from '@tauri-apps/plugin-opener'

const DISCORD_INVITE = 'https://discord.gg/aCd65HjyZ'

async function openDiscord() {
	await openUrl(DISCORD_INVITE)
}
</script>

<style scoped>
.ghostbyte-watermark {
	position: fixed;
	right: 0.75rem;
	bottom: 0.5rem;
	z-index: 60;
	display: flex;
	flex-direction: column;
	align-items: flex-end;
	gap: 0.05rem;
	user-select: none;
	text-align: right;
	line-height: 1.2;
	pointer-events: none;
}

.watermark-link {
	padding: 0;
	border: none;
	background: none;
	cursor: pointer;
	line-height: inherit;
	pointer-events: auto;
}

.ghostbyte-main {
	font-size: 0.8rem;
	font-weight: 700;
	letter-spacing: 0.01em;
	background: linear-gradient(
		90deg,
		#ff004c,
		#ff8a00,
		#ffe600,
		#28ff6f,
		#00e5ff,
		#2b6bff,
		#c400ff,
		#ff004c
	);
	background-size: 400% 100%;
	-webkit-background-clip: text;
	background-clip: text;
	color: transparent;
	animation: ghostbyte-rgb 6s linear infinite;
}

@keyframes ghostbyte-rgb {
	from {
		background-position: 0% 50%;
	}
	to {
		background-position: 400% 50%;
	}
}

@media (prefers-reduced-motion: reduce) {
	.ghostbyte-main {
		animation: none;
	}
}
</style>
