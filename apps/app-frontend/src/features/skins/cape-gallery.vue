<script setup lang="ts">
import { LogInIcon, SpinnerIcon, XIcon } from '@modrinth/assets'
import {
	Button,
	CapeButton,
	CapeLikeTextButton,
	defineMessages,
	injectNotificationManager,
	useVIntl,
} from '@modrinth/ui'
import { onMounted, ref } from 'vue'

import {
	type BlockiumAccount,
	type BlockiumCape,
	get as getAccount,
	listCapes,
	login,
	setCape,
} from '@/platform/app-lib/blockium-auth/commands'

const { formatMessage } = useVIntl()
const { addNotification, handleError } = injectNotificationManager()

const account = ref<BlockiumAccount | null>(null)
const capes = ref<BlockiumCape[]>([])
const loading = ref(true)
const signingIn = ref(false)
const savingCapeId = ref<number | null | undefined>(undefined)

const messages = defineMessages({
	description: {
		id: 'app.skins.capes.description',
		defaultMessage:
			'Blockium pelerin galerisi. Bir pelerin seç, hesabına kaydedilir ve sitede de görünür.',
	},
	noCape: {
		id: 'app.skins.capes.none',
		defaultMessage: 'Pelerinsiz',
	},
	noCapeTooltip: {
		id: 'app.skins.capes.none-tooltip',
		defaultMessage: 'Pelerini çıkar',
	},
	emptyTitle: {
		id: 'app.skins.capes.empty.title',
		defaultMessage: 'Galeri henüz boş',
	},
	emptyText: {
		id: 'app.skins.capes.empty.text',
		defaultMessage: 'Yöneticiler pelerin eklediğinde burada listelenecek.',
	},
	signedOutTitle: {
		id: 'app.skins.capes.signed-out.title',
		defaultMessage: 'Pelerinler için giriş yap',
	},
	signedOutText: {
		id: 'app.skins.capes.signed-out.text',
		defaultMessage:
			'Pelerin galerisi Blockium hesabına bağlı. Discord ile giriş yapman yeterli.',
	},
	signIn: {
		id: 'app.skins.capes.sign-in',
		defaultMessage: 'Discord ile giriş yap',
	},
	signingIn: {
		id: 'app.skins.capes.signing-in',
		defaultMessage: 'Tarayıcı bekleniyor…',
	},
	equipped: {
		id: 'app.skins.capes.equipped',
		defaultMessage: 'Pelerin kuşanıldı',
	},
	removed: {
		id: 'app.skins.capes.removed',
		defaultMessage: 'Pelerin çıkarıldı',
	},
	inGameNotice: {
		id: 'app.skins.capes.in-game-notice',
		defaultMessage:
			'Not: Pelerin seçimi Blockium hesabına kaydedilir. Çevrimdışı hesaplarda oyun içinde görünmesi için ek bir mod gerekir.',
	},
})

async function load(): Promise<void> {
	loading.value = true
	try {
		account.value = (await getAccount())?.account ?? null
		capes.value = account.value ? await listCapes() : []
	} catch (error) {
		handleError(error as Error)
		capes.value = []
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
		await load()
	} catch (error) {
		if ((error as { code?: string })?.code !== 'login_canceled') {
			handleError(error as Error)
		}
	} finally {
		signingIn.value = false
	}
}

async function equip(cape: BlockiumCape | null): Promise<void> {
	const targetId = cape?.id ?? null
	if (savingCapeId.value !== undefined) return
	if ((capes.value.find((item) => item.equipped)?.id ?? null) === targetId) return

	savingCapeId.value = targetId
	try {
		await setCape(targetId)
		capes.value = capes.value.map((item) => ({ ...item, equipped: item.id === targetId }))
		addNotification({
			type: 'success',
			title: formatMessage(targetId === null ? messages.removed : messages.equipped),
		})
	} catch (error) {
		handleError(error as Error)
	} finally {
		savingCapeId.value = undefined
	}
}

onMounted(load)
</script>

<template>
	<div class="flex flex-col gap-6">
		<p class="m-0 max-w-2xl text-secondary">{{ formatMessage(messages.description) }}</p>

		<div v-if="loading" class="flex items-center gap-3 text-secondary">
			<SpinnerIcon class="size-5 animate-spin" />
			<span>…</span>
		</div>

		<div
			v-else-if="!account"
			class="flex flex-col items-start gap-3 rounded-2xl border border-solid border-surface-5 bg-surface-3 p-5"
		>
			<span class="text-lg font-semibold text-contrast">
				{{ formatMessage(messages.signedOutTitle) }}
			</span>
			<p class="m-0 text-secondary">{{ formatMessage(messages.signedOutText) }}</p>
			<Button type="colored" color="brand" :disabled="signingIn" @click="signIn">
				<SpinnerIcon v-if="signingIn" class="animate-spin" />
				<LogInIcon v-else />
				{{ signingIn ? formatMessage(messages.signingIn) : formatMessage(messages.signIn) }}
			</Button>
		</div>

		<template v-else>
			<div
				v-if="capes.length === 0"
				class="flex flex-col gap-1 rounded-2xl border border-solid border-surface-5 bg-surface-3 p-5"
			>
				<span class="text-lg font-semibold text-contrast">
					{{ formatMessage(messages.emptyTitle) }}
				</span>
				<p class="m-0 text-secondary">{{ formatMessage(messages.emptyText) }}</p>
			</div>

			<div v-else class="flex flex-wrap gap-3">
				<CapeLikeTextButton
					:tooltip="formatMessage(messages.noCapeTooltip)"
					:highlighted="!capes.some((cape) => cape.equipped)"
					@click="equip(null)"
				>
					<template #icon>
						<SpinnerIcon v-if="savingCapeId === null" class="size-5 animate-spin" />
						<XIcon v-else class="size-5" />
					</template>
					<span>{{ formatMessage(messages.noCape) }}</span>
				</CapeLikeTextButton>

				<CapeButton
					v-for="cape in capes"
					:id="String(cape.id)"
					:key="cape.id"
					:texture="cape.url"
					:name="cape.name"
					:texture-width="cape.width"
					:texture-height="cape.height"
					:crop="cape.crop"
					:selected="cape.equipped"
					:faded="savingCapeId !== undefined && savingCapeId !== cape.id"
					@select="equip(cape)"
				/>
			</div>
		</template>

		<p class="m-0 max-w-2xl text-sm text-secondary">
			{{ formatMessage(messages.inGameNotice) }}
		</p>
	</div>
</template>
