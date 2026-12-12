<script setup lang="ts">
import { CircleSlashIcon, ImportIcon, LogInIcon, PlusIcon, SpinnerIcon } from '@modrinth/assets'
import {
	Button,
	defineMessages,
	injectNotificationManager,
	IntlFormatted,
	SplitButton,
	useVIntl,
} from '@modrinth/ui'
import { computed, inject, onMounted, onUnmounted, ref } from 'vue'

import blockiumIcon from '../../assets/welcome/blockium-icon.png'
import {
	type BlockiumAccount,
	get as getAccount,
	login,
} from '@/platform/app-lib/blockium-auth/commands'

const showCreationModal = inject<() => void>('showCreationModal')
const showImportModal = inject<() => void>('showImportModal')

const emit = defineEmits<{
	skip: []
}>()

const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()

const messages = defineMessages({
	welcomeTitle: {
		id: 'app.welcome-screen.title',
		defaultMessage: 'Welcome to Blockium',
	},
	welcomeDescription: {
		id: 'app.welcome-screen.description',
		defaultMessage: 'Ready to start playing?',
	},
	createInstance: {
		id: 'app.welcome-screen.create-instance',
		defaultMessage: 'Create an instance',
	},
	moreOptions: {
		id: 'app.welcome-screen.more-options',
		defaultMessage: 'More options',
	},
	skip: {
		id: 'app.welcome-screen.skip',
		defaultMessage: 'Skip',
	},
	quickCreateHint: {
		id: 'app.welcome-screen.quick-create-hint',
		defaultMessage: 'Press <shortcut>N</shortcut> to quick create an instance',
	},
	importPrompt: {
		id: 'app.welcome-screen.import-prompt',
		defaultMessage: 'Escaping another launcher?',
	},
	importFromLauncher: {
		id: 'app.welcome-screen.import-from-launcher',
		defaultMessage: 'Import from launcher',
	},
	accountTitle: {
		id: 'app.welcome-screen.account.title',
		defaultMessage: 'Oynamak için Discord ile giriş yap',
	},
	accountText: {
		id: 'app.welcome-screen.account.text',
		defaultMessage:
			'Blockium hesabı Discord ile açılır. E-posta veya şifre istemiyoruz; Minecraft hesabı da gerekmiyor.',
	},
	accountSignIn: {
		id: 'app.welcome-screen.account.sign-in',
		defaultMessage: 'Discord ile giriş yap',
	},
	accountSigningIn: {
		id: 'app.welcome-screen.account.signing-in',
		defaultMessage: 'Tarayıcı bekleniyor…',
	},
	accountSignedIn: {
		id: 'app.welcome-screen.account.signed-in',
		defaultMessage: '{name} olarak giriş yapıldı',
	},
})

const offline = ref(!navigator.onLine)
const account = ref<BlockiumAccount | null>(null)
const signingIn = ref(false)

const accountName = computed(
	() => account.value?.global_name || account.value?.username || '',
)

async function loadAccount(): Promise<void> {
	account.value = (await getAccount().catch(() => null))?.account ?? null
}

async function signIn(): Promise<void> {
	if (signingIn.value) return
	signingIn.value = true
	try {
		const credentials = await login()
		account.value = credentials.account
	} catch (error) {
		if ((error as { code?: string })?.code !== 'login_canceled') {
			handleError(error as Error)
		}
	} finally {
		signingIn.value = false
	}
}

const createOptions = computed(() => [
	{
		id: 'skip',
		label: formatMessage(messages.skip),
		icon: CircleSlashIcon,
		action: () => emit('skip'),
	},
])

function handleOffline() {
	offline.value = true
}

function handleOnline() {
	offline.value = false
}

function handleQuickCreate(event: KeyboardEvent) {
	const target = event.target as HTMLElement | null
	if (
		event.key.toLowerCase() !== 'n' ||
		event.repeat ||
		event.metaKey ||
		event.ctrlKey ||
		event.altKey ||
		target?.isContentEditable ||
		['INPUT', 'TEXTAREA', 'SELECT'].includes(target?.tagName ?? '')
	) {
		return
	}

	if (!offline.value) {
		event.preventDefault()
		showCreationModal?.()
	}
}

onMounted(() => {
	window.addEventListener('offline', handleOffline)
	window.addEventListener('online', handleOnline)
	window.addEventListener('keydown', handleQuickCreate)
	void loadAccount()
})

onUnmounted(() => {
	window.removeEventListener('offline', handleOffline)
	window.removeEventListener('online', handleOnline)
	window.removeEventListener('keydown', handleQuickCreate)
})
</script>

<template>
	<div class="flex flex-col min-h-full px-6 pb-6 pt-16">
		<div class="relative flex grow items-center justify-center">
			<div class="relative isolate flex flex-col items-center gap-6">
				<div
					class="dot-pattern pointer-events-none absolute left-1/2 -top-52 -z-10 h-[29.875rem] w-[min(25.9375rem,80vw)] -translate-x-1/2 rounded-2xl [@media(max-height:700px)]:h-[23rem]"
					aria-hidden="true"
				/>
				<div class="size-[6.25rem]">
					<img
						:src="blockiumIcon"
						alt=""
						class="pointer-events-none size-full object-contain drop-shadow-[0_0_24px_rgba(43,107,255,0.35)]"
					/>
				</div>
				<div class="flex flex-col items-center gap-2">
					<h1 class="m-0 flex items-center gap-2 text-2xl font-semibold leading-8 text-contrast">
						{{ formatMessage(messages.welcomeTitle) }}
					</h1>
					<p class="m-0 text-center text-base leading-6 text-primary">
						{{ formatMessage(messages.welcomeDescription) }}
					</p>
				</div>

				<div
					class="flex w-72 flex-col items-start gap-3 rounded-2xl border border-solid border-surface-5 bg-surface-3 p-4 text-left"
				>
					<span class="text-base font-semibold leading-6 text-contrast">
						{{ formatMessage(messages.accountTitle) }}
					</span>
					<p v-if="account" class="m-0 text-sm leading-5 text-secondary">
						{{ formatMessage(messages.accountSignedIn, { name: accountName }) }}
					</p>
					<p v-else class="m-0 text-sm leading-5 text-secondary">
						{{ formatMessage(messages.accountText) }}
					</p>
					<Button
						v-if="!account"
						type="colored"
						color="brand"
						size="lg"
						class="w-full"
						:disabled="signingIn || offline"
						@click="signIn"
					>
						<SpinnerIcon v-if="signingIn" class="animate-spin" />
						<LogInIcon v-else />
						{{
							signingIn
								? formatMessage(messages.accountSigningIn)
								: formatMessage(messages.accountSignIn)
						}}
					</Button>
				</div>

				<div class="flex w-72 flex-col items-center gap-4">
					<SplitButton
						type="colored"
						color="brand"
						size="lg"
						class="!shadow-none"
						:options="createOptions"
						:menu-label="formatMessage(messages.moreOptions)"
						:primary-disabled="offline"
						@click="showCreationModal?.()"
					>
						<PlusIcon />
						{{ formatMessage(messages.createInstance) }}
					</SplitButton>
					<span class="flex items-center gap-1 text-sm leading-5 text-secondary">
						<IntlFormatted :message-id="messages.quickCreateHint">
							<template #shortcut="{ children }">
								<kbd
									class="inline-flex h-5 min-w-5 items-center justify-center rounded-md border border-solid border-surface-5 bg-button-bg px-1 text-xs font-normal leading-4 text-primary"
								>
									<component :is="() => children" />
								</kbd>
							</template>
						</IntlFormatted>
					</span>
				</div>
			</div>
		</div>
		<div
			class="flex flex-col h-max items-center justify-end gap-4 text-sm leading-5 text-secondary"
		>
			<span class="whitespace-nowrap">{{ formatMessage(messages.importPrompt) }}</span>
			<Button size="lg" class="!font-medium" :disabled="offline" @click="showImportModal?.()">
				<ImportIcon />
				{{ formatMessage(messages.importFromLauncher) }}
			</Button>
		</div>
	</div>
</template>

<style scoped>
.dot-pattern {
	background-image: radial-gradient(
		circle,
		color-mix(in srgb, var(--color-text-primary) 25%, transparent) 0.5px,
		transparent 0.75px
	);
	background-size: 0.5625rem 0.5625rem;
	opacity: 0.8;
	-webkit-mask-image: radial-gradient(ellipse at center, black 10%, transparent 68%);
	mask-image: radial-gradient(ellipse at center, black 10%, transparent 68%);
	-webkit-mask-repeat: no-repeat;
	mask-repeat: no-repeat;
}
</style>
