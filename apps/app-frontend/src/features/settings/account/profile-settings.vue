<script setup lang="ts">
import {
	LogInIcon,
	LogOutIcon,
	RefreshCwIcon,
	ShieldIcon,
	ShirtIcon,
	SpinnerIcon,
	UserIcon,
} from '@modrinth/assets'
import { Button, defineMessages, injectNotificationManager, useVIntl } from '@modrinth/ui'
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'

import { injectAppSettingsModal } from '@/features/settings/app-settings-modal/context'
import {
	type BlockiumAccount,
	cancelLogin,
	get as getAccount,
	login,
	logout,
	SITE_URL,
} from '@/platform/app-lib/blockium-auth/commands'
import { openExternalUrl } from '@/platform/external-links'

const { formatMessage } = useVIntl()
const { addNotification, handleError } = injectNotificationManager()

const account = ref<BlockiumAccount | null>(null)
const loading = ref(true)
const signingIn = ref(false)

const messages = defineMessages({
	title: {
		id: 'app.settings.account.blockium.title',
		defaultMessage: 'Blockium hesabı',
	},
	description: {
		id: 'app.settings.account.blockium.description',
		defaultMessage:
			'Blockium\'a giriş Discord ile yapılır. Giriş yaptığında pelerinlerini buradan seçebilir ve oynamaya başlayabilirsin.',
	},
	signIn: {
		id: 'app.settings.account.blockium.sign-in',
		defaultMessage: 'Discord ile giriş yap',
	},
	signInHint: {
		id: 'app.settings.account.blockium.sign-in-hint',
		defaultMessage: 'Tarayıcıda açılan sayfada Discord hesabını onayla.',
	},
	signingIn: {
		id: 'app.settings.account.blockium.signing-in',
		defaultMessage: 'Tarayıcı bekleniyor…',
	},
	cancel: {
		id: 'app.settings.account.blockium.cancel',
		defaultMessage: 'Vazgeç',
	},
	signOut: {
		id: 'app.settings.account.blockium.sign-out',
		defaultMessage: 'Çıkış yap',
	},
	signedOutTitle: {
		id: 'app.settings.account.blockium.signed-out-title',
		defaultMessage: 'Henüz giriş yapmadın',
	},
	signedOutText: {
		id: 'app.settings.account.blockium.signed-out-text',
		defaultMessage:
			'Oynamak için Blockium hesabınla giriş yapman gerekiyor. Minecraft hesabı ya da e-posta istemiyoruz.',
	},
	signOutTitle: {
		id: 'app.settings.account.blockium.signed-out',
		defaultMessage: 'Çıkış yapıldı',
	},
	profileLink: {
		id: 'app.settings.account.blockium.profile-link',
		defaultMessage: 'Site profilini aç',
	},
	capesLink: {
		id: 'app.settings.account.blockium.capes-link',
		defaultMessage: 'Pelerinleri seç',
	},
	adminBadge: {
		id: 'app.settings.account.blockium.admin',
		defaultMessage: 'Yönetici',
	},
	refresh: {
		id: 'app.settings.account.blockium.refresh',
		defaultMessage: 'Hesabı yenile',
	},
})

const router = useRouter()
const settingsModal = injectAppSettingsModal()

async function openCapes(): Promise<void> {
	settingsModal.close()
	await router.push('/skins?tab=capes')
}

function openProfilePage(): void {
	openExternalUrl(`${SITE_URL}/hesap/`).catch((error) => handleError(error as Error))
}

const displayName = computed(
	() => account.value?.global_name || account.value?.username || '',
)
const handle = computed(() => (account.value ? `@${account.value.username}` : ''))
const initial = computed(() => displayName.value.trim().slice(0, 1).toUpperCase() || '?')

async function load(): Promise<void> {
	loading.value = true
	try {
		account.value = (await getAccount())?.account ?? null
	} catch (error) {
		handleError(error as Error)
	} finally {
		loading.value = false
	}
}

async function signIn(): Promise<void> {
	if (signingIn.value) return
	signingIn.value = true
	try {
		const credentials = await login()
		account.value = credentials.account
		addNotification({
			type: 'success',
			title: formatMessage(messages.title),
			text: `${credentials.account.global_name || credentials.account.username} olarak giriş yapıldı.`,
		})
	} catch (error) {
		if ((error as { code?: string })?.code !== 'login_canceled') {
			handleError(error as Error)
		}
	} finally {
		signingIn.value = false
	}
}

async function signOut(): Promise<void> {
	try {
		await logout()
		account.value = null
		addNotification({ type: 'success', title: formatMessage(messages.signOutTitle) })
	} catch (error) {
		handleError(error as Error)
	}
}

async function stopSignIn(): Promise<void> {
	await cancelLogin().catch(() => {})
}

onMounted(load)
</script>

<template>
	<div class="flex flex-col gap-6">
		<div>
			<h2 class="m-0 text-lg font-semibold text-contrast">{{ formatMessage(messages.title) }}</h2>
			<p class="m-0 mt-1">{{ formatMessage(messages.description) }}</p>
		</div>

		<div
			v-if="loading"
			class="flex items-center gap-3 rounded-2xl border border-solid border-surface-4 bg-surface-2 p-4"
		>
			<SpinnerIcon class="size-5 animate-spin text-secondary" />
			<span class="text-secondary">…</span>
		</div>

		<div
			v-else-if="account"
			class="overflow-hidden rounded-2xl border border-solid border-surface-4 bg-surface-2"
		>
			<div class="flex items-start gap-4 p-4">
				<img
					v-if="account.avatar_url"
					class="size-14 shrink-0 rounded-full bg-surface-4"
					:src="account.avatar_url"
					:alt="displayName"
				/>
				<div
					v-else
					class="flex size-14 shrink-0 items-center justify-center rounded-full bg-surface-4 text-xl font-bold text-contrast"
					aria-hidden="true"
				>
					{{ initial }}
				</div>

				<div class="min-w-0 flex-1">
					<div class="flex min-w-0 flex-wrap items-center gap-2">
						<span class="truncate text-lg font-semibold text-contrast">{{ displayName }}</span>
						<span
							v-if="account.admin"
							class="flex shrink-0 items-center gap-1 rounded-full bg-highlight-purple px-2 py-0.5 text-xs font-semibold text-purple"
						>
							<ShieldIcon class="size-3.5" />
							{{ formatMessage(messages.adminBadge) }}
						</span>
					</div>
					<p class="m-0 truncate text-sm text-secondary">{{ handle }}</p>
				</div>

				<Button
					class="shrink-0"
					:aria-label="formatMessage(messages.refresh)"
					:title="formatMessage(messages.refresh)"
					@click="load"
				>
					<RefreshCwIcon class="size-4" />
				</Button>
			</div>

			<div
				class="flex flex-wrap items-center gap-2 border-0 border-t border-solid border-surface-4 bg-surface-3 p-3"
			>
				<Button @click="openProfilePage">
					<UserIcon class="size-4" />
					{{ formatMessage(messages.profileLink) }}
				</Button>
				<Button @click="openCapes">
					<ShirtIcon class="size-4" />
					{{ formatMessage(messages.capesLink) }}
				</Button>
				<Button class="ml-auto" @click="signOut">
					<LogOutIcon class="size-4" />
					{{ formatMessage(messages.signOut) }}
				</Button>
			</div>
		</div>

		<div
			v-else
			class="flex flex-col items-start gap-3 rounded-2xl border border-solid border-dashed border-surface-4 bg-surface-2 p-5"
		>
			<div class="flex items-center gap-2 text-contrast">
				<UserIcon class="size-5 text-secondary" />
				<span class="font-semibold">{{ formatMessage(messages.signedOutTitle) }}</span>
			</div>
			<p class="m-0 text-secondary">{{ formatMessage(messages.signedOutText) }}</p>

			<div class="flex flex-wrap items-center gap-2">
				<Button type="colored" color="brand" :disabled="signingIn" @click="signIn">
					<SpinnerIcon v-if="signingIn" class="size-4 animate-spin" />
					<LogInIcon v-else class="size-4" />
					{{ signingIn ? formatMessage(messages.signingIn) : formatMessage(messages.signIn) }}
				</Button>
				<Button v-if="signingIn" @click="stopSignIn">
					{{ formatMessage(messages.cancel) }}
				</Button>
			</div>

			<p v-if="signingIn" class="m-0 text-sm text-secondary">
				{{ formatMessage(messages.signInHint) }}
			</p>
		</div>
	</div>
</template>
