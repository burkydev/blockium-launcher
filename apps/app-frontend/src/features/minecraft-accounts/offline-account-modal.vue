<template>
	<NewModal ref="modal" :header="formatMessage(messages.header)" max-width="480px" no-padding>
		<div class="flex flex-col gap-5 px-6 pt-4 pb-6">
			<p class="m-0 text-secondary">
				{{ formatMessage(messages.description) }}
			</p>
			<input
				v-model="nameInput"
				class="w-full rounded-xl bg-button-bg px-4 py-3 text-lg text-primary outline-none ring-1 ring-surface-5 focus:ring-brand"
				type="text"
				maxlength="16"
				autofocus
				:placeholder="formatMessage(messages.placeholder)"
				@keyup.enter="save"
			/>
			<Button type="colored" color="brand" :disabled="!nameInput.trim() || saving" @click="save">
				<SpinnerIcon v-if="saving" class="animate-spin" />
				{{ formatMessage(messages.play) }}
			</Button>
		</div>
	</NewModal>
</template>

<script setup lang="ts">
import { SpinnerIcon } from '@modrinth/assets'
import { Button, defineMessages, injectNotificationManager, NewModal, useVIntl } from '@modrinth/ui'
import { ref } from 'vue'

import { create_offline_account } from '@/helpers/auth'

const emit = defineEmits<{
	created: [name: string]
}>()

const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()

const modal = ref<InstanceType<typeof NewModal>>()
const nameInput = ref('')
const saving = ref(false)

const messages = defineMessages({
	header: {
		id: 'offline-account.header',
		defaultMessage: 'Choose your player name',
	},
	description: {
		id: 'offline-account.description',
		defaultMessage:
			'Blockium plays offline, so no Microsoft account is needed. Just pick the name you want to be known by.',
	},
	placeholder: {
		id: 'offline-account.placeholder',
		defaultMessage: 'Player name',
	},
	play: {
		id: 'offline-account.play',
		defaultMessage: 'Start playing',
	},
})

function show() {
	if (!nameInput.value) nameInput.value = ''
	modal.value?.show()
}

async function save() {
	const name = nameInput.value.trim()
	if (!name || saving.value) return

	saving.value = true
	try {
		await create_offline_account(name)
		modal.value?.hide()
		emit('created', name)
	} catch (error) {
		handleError(error)
	} finally {
		saving.value = false
	}
}

defineExpose({ show })
</script>
