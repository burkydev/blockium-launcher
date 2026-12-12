<template>
	<NewModal ref="modal" :header="formatMessage(messages.header)" max-width="520px">
		<div class="flex flex-col gap-4">
			<template v-if="stage === 'ask'">
				<p class="m-0 text-sm text-secondary">{{ formatMessage(messages.body) }}</p>
				<ul class="m-0 flex list-none flex-col gap-1 p-0 text-xs text-secondary">
					<li v-for="item in packageList" :key="item" class="flex items-center gap-2">
						<CheckIcon class="size-3.5 shrink-0 text-brand" aria-hidden="true" />
						{{ item }}
					</li>
				</ul>
				<p class="m-0 text-xs text-secondary">{{ formatMessage(messages.compatNote) }}</p>
			</template>

			<template v-else-if="stage === 'working'">
				<div class="flex items-center gap-3">
					<SpinnerIcon class="size-5 shrink-0 animate-spin text-secondary" aria-hidden="true" />
					<div class="flex min-w-0 flex-col">
						<strong class="text-sm font-semibold text-contrast">
							{{ formatMessage(messages.installing) }}
						</strong>
						<span class="truncate text-xs text-secondary">{{ progressText }}</span>
					</div>
				</div>
			</template>

			<template v-else>
				<p class="m-0 text-sm text-secondary">
					{{ formatMessage(messages.done, { installed, skipped }) }}
				</p>
				<p v-if="skipped" class="m-0 text-xs text-secondary">
					{{ formatMessage(messages.skippedNote) }}
				</p>
			</template>
		</div>

		<template #actions>
			<div class="flex justify-end gap-2">
				<template v-if="stage === 'ask'">
					<Button type="outlined" @click="answer(false)">
						<XIcon />
						{{ formatMessage(messages.no) }}
					</Button>
					<Button type="colored" color="brand" @click="answer(true)">
						<CheckIcon />
						{{ formatMessage(messages.yes) }}
					</Button>
				</template>
				<Button v-else-if="stage === 'done'" type="colored" color="brand" @click="close">
					{{ formatMessage(messages.close) }}
				</Button>
			</div>
		</template>
	</NewModal>
</template>

<script setup lang="ts">
import { CheckIcon, SpinnerIcon, XIcon } from '@modrinth/assets'
import { Button, defineMessages, NewModal, useVIntl } from '@modrinth/ui'
import { ref } from 'vue'

const { formatMessage } = useVIntl()

const messages = defineMessages({
	header: {
		id: 'app.instance.create.optimization-header',
		defaultMessage: 'Download basic optimization mods?',
	},
	body: {
		id: 'app.instance.create.optimization-body',
		defaultMessage:
			'We can install well-known performance mods that match your Minecraft version and mod loader. You can skip this and add mods later.',
	},
	compatNote: {
		id: 'app.instance.create.optimization-compat',
		defaultMessage:
			'Only the versions that fit this setup are installed. Anything incompatible is skipped so the game keeps working.',
	},
	installing: {
		id: 'app.instance.create.optimization-installing',
		defaultMessage: 'Adding optimization mods',
	},
	done: {
		id: 'app.instance.create.optimization-done',
		defaultMessage:
			'{installed} mods added and downloading in the background. {skipped} mods skipped.',
	},
	skippedNote: {
		id: 'app.instance.create.optimization-skipped-note',
		defaultMessage: 'Skipped mods do not support this Minecraft version or mod loader.',
	},
	yes: { id: 'app.instance.create.optimization-yes', defaultMessage: 'Yes, install' },
	no: { id: 'app.instance.create.optimization-no', defaultMessage: 'No thanks' },
	close: { id: 'app.instance.create.optimization-close', defaultMessage: 'Close' },
})

const packageList = [
	'Sodium',
	'Lithium',
	'FerriteCore',
	'ImmediatelyFast',
	'Entity Culling',
	'ModernFix',
	'C2ME',
	'Krypton',
	'Noisium',
	'More Culling',
]

type Stage = 'ask' | 'working' | 'done'

const modal = ref<InstanceType<typeof NewModal>>()
const stage = ref<Stage>('ask')
const progressText = ref('')
const installed = ref(0)
const skipped = ref(0)

let runInstall:
	| ((onProgress: (text: string) => void) => Promise<{ installed: string[]; skipped: string[] }>)
	| null = null

function show(options: {
	onInstall: (
		onProgress: (text: string) => void,
	) => Promise<{ installed: string[]; skipped: string[] }>
}) {
	stage.value = 'ask'
	progressText.value = ''
	installed.value = 0
	skipped.value = 0
	runInstall = options.onInstall
	modal.value?.show()
}

async function answer(value: boolean) {
	if (!value || !runInstall) {
		modal.value?.hide()
		return
	}
	stage.value = 'working'
	progressText.value = ''
	try {
		const report = await runInstall((text) => {
			progressText.value = text
		})
		installed.value = report.installed.length
		skipped.value = report.skipped.length
	} catch {
		installed.value = 0
		skipped.value = packageList.length
	}
	stage.value = 'done'
}

function close() {
	modal.value?.hide()
}

defineExpose({ show })
</script>
