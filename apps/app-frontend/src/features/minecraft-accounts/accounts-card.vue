<template>
	<div
		v-if="selectedAccount"
		class="flex items-center gap-2 bg-button-bg border border-solid border-surface-5 rounded-xl p-3 mt-2"
	>
		<div
			class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-surface-4 text-brand"
		>
			<UserIcon class="size-5" />
		</div>
		<div class="flex flex-col items-start w-full min-w-0">
			<span class="truncate w-full text-left font-semibold">{{ selectedAccount.profile.name }}</span>
			<span class="text-secondary text-xs">{{ formatMessage(messages.offlineAccount) }}</span>
		</div>
		<IconButton
			v-tooltip="formatMessage(messages.changeName)"
			type="quiet"
			:label="formatMessage(messages.changeName)"
			@click="startEditing"
		>
			<EditIcon />
		</IconButton>
	</div>
	<div
		v-else
		class="flex flex-col gap-3 bg-button-bg border border-solid border-surface-5 rounded-xl p-3 mt-2"
	>
		<span>{{ formatMessage(messages.enterName) }}</span>
		<input
			v-model="nameInput"
			class="w-full rounded-lg bg-button-bg px-3 py-2 text-primary outline-none ring-1 ring-surface-5 focus:ring-brand"
			type="text"
			maxlength="16"
			:placeholder="formatMessage(messages.namePlaceholder)"
			@keyup.enter="submitName"
		/>
		<Button type="colored" color="brand" :disabled="!nameInput.trim()" @click="submitName">
			<CheckIcon />
			{{ formatMessage(messages.saveName) }}
		</Button>
	</div>

	<div
		v-if="editing && selectedAccount"
		class="flex flex-col gap-3 bg-button-bg border border-solid border-surface-5 rounded-xl p-3 mt-2"
	>
		<span>{{ formatMessage(messages.enterName) }}</span>
		<input
			v-model="nameInput"
			class="w-full rounded-lg bg-button-bg px-3 py-2 text-primary outline-none ring-1 ring-surface-5 focus:ring-brand"
			type="text"
			maxlength="16"
			:placeholder="formatMessage(messages.namePlaceholder)"
			@keyup.enter="submitName"
		/>
		<div class="flex gap-2">
			<Button class="flex-1" @click="cancelEditing">{{ formatMessage(messages.cancel) }}</Button>
			<Button type="colored" color="brand" class="flex-1" :disabled="!nameInput.trim()" @click="submitName">
				{{ formatMessage(messages.saveName) }}
			</Button>
		</div>
	</div>
</template>

<script setup lang="ts">
import { CheckIcon, EditIcon, UserIcon } from '@modrinth/assets'
import { Button, defineMessages, IconButton, injectNotificationManager, useVIntl } from '@modrinth/ui'
import type { Ref } from 'vue'
import { computed, ref } from 'vue'

import { create_offline_account, get_default_user, users } from '@/helpers/auth'
import type { Skin } from '@/helpers/skins'

const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()

const emit = defineEmits<{
	change: []
}>()

type MinecraftCredential = {
	profile: {
		id: string
		name: string
	}
}

const accounts: Ref<MinecraftCredential[]> = ref([])
const defaultUser = ref<string | undefined>()
const nameInput = ref('')
const editing = ref(false)

async function refreshValues() {
	defaultUser.value = await get_default_user().catch(handleError)
	const userList = await users().catch(handleError)
	accounts.value = Array.isArray(userList) ? [...userList] : []
}

defineExpose({
	refreshValues,
	setEquippedSkin: (_skin: Skin) => {},
	setLoginDisabled: (_value: boolean) => {},
	login: showNamePrompt,
	loginDisabled: computed(() => false),
})

await refreshValues()

const selectedAccount = computed(() =>
	accounts.value.find((account) => account.profile.id === defaultUser.value),
)

function showNamePrompt() {
	editing.value = false
	nameInput.value = ''
}

function startEditing() {
	nameInput.value = selectedAccount.value?.profile.name ?? ''
	editing.value = true
}

function cancelEditing() {
	editing.value = false
	nameInput.value = ''
}

async function submitName() {
	const name = nameInput.value.trim()
	if (!name) return

	await create_offline_account(name).catch(handleError)
	await refreshValues()
	editing.value = false
	nameInput.value = ''
	emit('change')
}

const messages = defineMessages({
	offlineAccount: {
		id: 'minecraft-account.offline',
		defaultMessage: 'Offline account',
	},
	enterName: {
		id: 'minecraft-account.enter-name',
		defaultMessage: 'Enter a player name to play',
	},
	namePlaceholder: {
		id: 'minecraft-account.name-placeholder',
		defaultMessage: 'Player name',
	},
	saveName: {
		id: 'minecraft-account.save-name',
		defaultMessage: 'Save name',
	},
	changeName: {
		id: 'minecraft-account.change-name',
		defaultMessage: 'Change name',
	},
	cancel: {
		id: 'minecraft-account.cancel',
		defaultMessage: 'Cancel',
	},
})
</script>
