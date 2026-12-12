<template>
	<Transition name="splash-fade" @after-leave="onAfterLeave">
		<div v-if="!doneLoading" class="splash-screen" :class="`${theme.active}-mode`">
			<div class="splash-backdrop" aria-hidden="true"></div>

			<div class="glass-card" data-tauri-drag-region>
				<div class="brand-row">
					<div class="logo-ring" aria-hidden="true">
						<img class="app-logo" src="@/assets/blockium-logo.png" alt="" />
					</div>
					<span class="wordmark">BLOCKIUM</span>
				</div>

				<p class="splash-tagline">{{ formatMessage(messages.tagline) }}</p>

				<div class="loading-track" role="progressbar" :aria-valuenow="Math.round(progress)">
					<div class="loading-track__fill" :style="{ width: `${progress}%` }"></div>
				</div>
				<span class="splash-status">
					{{ message ?? formatMessage(messages.status) }}
				</span>
			</div>
		</div>
	</Transition>
</template>

<script setup>
import { defineMessages, injectLoadingState, useVIntl } from '@modrinth/ui'
import { computed, onMounted, ref, watch } from 'vue'

import { useAppEvent } from '@/composables/use-app-event'
import { useTheme } from '@/composables/use-theme.ts'
import { debugStartup } from '@/helpers/startup-debug'

const theme = useTheme()
const { formatMessage } = useVIntl()

const messages = defineMessages({
	movingAppDirectory: {
		id: 'app.splash.moving-app-directory',
		defaultMessage: 'Moving your app directory...',
	},
	status: {
		id: 'app.splash.status',
		defaultMessage: 'Preparing your launcher',
	},
	tagline: {
		id: 'app.splash.tagline',
		defaultMessage: 'Minecraft, hazır.',
	},
})

const doneLoading = ref(false)
const loadingProgress = ref(0)
const directoryMoveFraction = ref(null)

const progress = computed(() =>
	directoryMoveFraction.value === null
		? Math.min(loadingProgress.value, 100)
		: directoryMoveFraction.value * 100,
)
const message = computed(() =>
	directoryMoveFraction.value === null ? null : formatMessage(messages.movingAppDirectory),
)

const MIN_DISPLAY_MS = 1400
const mountedAt = Date.now()

const loading = injectLoadingState()
onMounted(() => debugStartup('Splash mounted'))

function onAfterLeave() {
	debugStartup('Splash fade completed', { displayedMs: Date.now() - mountedAt })
	loading.setEnabled(true)
}

watch(
	[loading.barEnabled, loading.pending],
	([barEnabled, pending]) => {
		debugStartup('Splash loading state changed', { barEnabled, pending })
		if (barEnabled) {
			return
		}

		if (pending) {
			loadingProgress.value = 0
			fakeLoadingIncrease()
			return
		}

		const elapsed = Date.now() - mountedAt
		const delay = Math.max(0, MIN_DISPLAY_MS - elapsed)
		debugStartup('Splash dismissal scheduled', { delayMs: delay, displayedMs: elapsed })

		setTimeout(() => {
			if (loading.pending.value) {
				debugStartup('Splash dismissal deferred: new loading work')
				return
			}
			doneLoading.value = true
			debugStartup('Splash fade started', { displayedMs: Date.now() - mountedAt })
		}, delay)
	},
	{ immediate: true },
)

function fakeLoadingIncrease() {
	if (loadingProgress.value < 92) {
		setTimeout(() => {
			loadingProgress.value += 1.6
			fakeLoadingIncrease()
		}, 16)
	}
}

useAppEvent('loading', (e) => {
	if (e.event.type === 'directory_move') {
		directoryMoveFraction.value = e.fraction ?? null
	}
})
</script>

<style scoped>
.splash-screen {
	position: fixed;
	inset: 0;
	z-index: 10000;
	display: grid;
	place-items: center;
	overflow: hidden;
	background: var(--color-bg);
	color: var(--color-contrast);
}

.splash-fade-leave-active {
	transition: opacity 0.35s ease-in-out;
}

.splash-fade-leave-to {
	opacity: 0;
}

.splash-backdrop {
	position: absolute;
	inset: 0;
	opacity: 0.55;
	filter: blur(60px);
}

.splash-backdrop::before,
.splash-backdrop::after {
	content: '';
	position: absolute;
	width: 42vmax;
	height: 42vmax;
	border-radius: 50%;
	background: var(--color-brand);
}

.splash-backdrop::before {
	top: -14vmax;
	left: -8vmax;
	opacity: 0.22;
	animation: drift-a 18s ease-in-out infinite alternate;
}

.splash-backdrop::after {
	right: -10vmax;
	bottom: -16vmax;
	opacity: 0.16;
	animation: drift-b 22s ease-in-out infinite alternate;
}

.glass-card {
	position: relative;
	z-index: 1;
	display: flex;
	flex-direction: column;
	align-items: center;
	gap: 0.85rem;
	padding: 2rem 2.6rem 1.7rem;
	overflow: hidden;
	border: 1px solid color-mix(in srgb, white 12%, transparent);
	border-radius: 22px;
	background: color-mix(in srgb, var(--color-bg-raised) 45%, transparent);
	box-shadow:
		0 24px 70px -28px rgb(0 0 0 / 0.65),
		inset 0 1px 0 color-mix(in srgb, white 10%, transparent);
	backdrop-filter: blur(20px) saturate(1.15);
	animation: card-in 0.65s cubic-bezier(0.16, 1, 0.3, 1) both;
}

.glass-card::after {
	content: '';
	position: absolute;
	inset: 0;
	background: linear-gradient(
		108deg,
		transparent 38%,
		color-mix(in srgb, white 14%, transparent) 50%,
		transparent 62%
	);
	transform: translateX(-130%);
	animation: sheen 6s cubic-bezier(0.4, 0, 0.2, 1) 1.1s infinite;
	pointer-events: none;
}

.brand-row {
	display: flex;
	align-items: center;
	gap: 0.8rem;
	animation: rise 0.6s cubic-bezier(0.16, 1, 0.3, 1) 0.08s both;
}

.logo-ring {
	display: grid;
	place-items: center;
	width: 3.6rem;
	height: 3.6rem;
	border: 1px solid color-mix(in srgb, white 14%, transparent);
	border-radius: 50%;
	background: color-mix(in srgb, white 5%, transparent);
	box-shadow: inset 0 1px 0 color-mix(in srgb, white 12%, transparent);
	animation: ring-breathe 3.6s ease-in-out infinite;
}

.app-logo {
	height: 2.1rem;
	width: auto;
	object-fit: contain;
}

.wordmark {
	font-size: 1.85rem;
	font-weight: 700;
	letter-spacing: 0.16em;
	line-height: 1;
	color: var(--color-contrast);
	user-select: none;
}

.splash-tagline {
	margin: 0;
	font-size: 0.7rem;
	letter-spacing: 0.2em;
	text-transform: uppercase;
	color: var(--color-secondary);
	animation: rise 0.6s cubic-bezier(0.16, 1, 0.3, 1) 0.18s both;
}

.loading-track {
	position: relative;
	width: 12.5rem;
	height: 2px;
	margin-top: 0.35rem;
	overflow: hidden;
	border-radius: 999px;
	background: color-mix(in srgb, var(--color-contrast) 12%, transparent);
	animation: rise 0.6s cubic-bezier(0.16, 1, 0.3, 1) 0.26s both;
}

.loading-track__fill {
	position: relative;
	height: 100%;
	border-radius: 999px;
	background: linear-gradient(90deg, var(--color-brand), #7dd3fc);
	transition: width 0.4s cubic-bezier(0.16, 1, 0.3, 1);
}

.loading-track__fill::after {
	content: '';
	position: absolute;
	inset: 0;
	border-radius: 999px;
	background: linear-gradient(90deg, transparent, rgb(255 255 255 / 0.55), transparent);
	transform: translateX(-100%);
	animation: shimmer 1.6s ease-in-out infinite;
}

.splash-status {
	min-height: 1rem;
	font-size: 0.68rem;
	color: var(--color-secondary);
	animation: rise 0.6s cubic-bezier(0.16, 1, 0.3, 1) 0.34s both;
}

@keyframes card-in {
	from {
		opacity: 0;
		transform: scale(0.96) translateY(8px);
	}
	to {
		opacity: 1;
		transform: scale(1) translateY(0);
	}
}

@keyframes rise {
	from {
		opacity: 0;
		transform: translateY(10px);
	}
	to {
		opacity: 1;
		transform: translateY(0);
	}
}

@keyframes sheen {
	0%,
	55% {
		transform: translateX(-130%);
	}
	90%,
	100% {
		transform: translateX(130%);
	}
}

@keyframes shimmer {
	from {
		transform: translateX(-100%);
	}
	to {
		transform: translateX(100%);
	}
}

@keyframes ring-breathe {
	0%,
	100% {
		transform: scale(1);
	}
	50% {
		transform: scale(1.05);
	}
}

@keyframes drift-a {
	from {
		transform: translate3d(0, 0, 0) scale(1);
	}
	to {
		transform: translate3d(6vmax, 4vmax, 0) scale(1.12);
	}
}

@keyframes drift-b {
	from {
		transform: translate3d(0, 0, 0) scale(1.08);
	}
	to {
		transform: translate3d(-5vmax, -4vmax, 0) scale(1);
	}
}

@media (prefers-reduced-motion: reduce) {
	.splash-backdrop::before,
	.splash-backdrop::after,
	.logo-ring,
	.glass-card,
	.glass-card::after,
	.brand-row,
	.splash-tagline,
	.loading-track,
	.splash-status {
		animation: none;
	}

	.loading-track__fill::after {
		animation: none;
		opacity: 0;
	}
}
</style>
