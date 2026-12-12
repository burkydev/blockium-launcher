<script setup lang="ts">
import { PlayIcon, SpinnerIcon, StarIcon } from '@modrinth/assets'
import {
	Button,
	defineMessages,
	injectNotificationManager,
	NewModal,
	ReadyTransition,
	useVIntl,
} from '@modrinth/ui'
import { useQuery } from '@tanstack/vue-query'
import { computed, ref } from 'vue'

import { getInstanceIconUrl } from '@/helpers/instance'
import type { GameInstance } from '@/helpers/types'
import { start_join_server } from '@/helpers/worlds.ts'
import { instanceListQueryOptions } from '@/pages/instance/query-options'
import { type LauncherServer, launcherServers } from '@/platform/app-lib/blockium-content/commands'

const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()

const messages = defineMessages({
	heading: {
		id: 'app.instance.servers.heading',
		defaultMessage: 'Servers you can play',
	},
	description: {
		id: 'app.instance.servers.description',
		defaultMessage:
			'Pick a server, choose an instance, and jump straight in. Servers are managed by the Blockium team.',
	},
	join: {
		id: 'app.instance.servers.join',
		defaultMessage: 'Join',
	},
	empty: {
		id: 'app.instance.servers.empty',
		defaultMessage: 'No servers published yet',
	},
	emptyDescription: {
		id: 'app.instance.servers.empty-description',
		defaultMessage: 'Check back soon.',
	},
	pickTitle: {
		id: 'app.instance.servers.pick-title',
		defaultMessage: 'Open {server} with which instance?',
	},
	pickDescription: {
		id: 'app.instance.servers.pick-description',
		defaultMessage:
			'The chosen instance starts and connects to the server. Its Minecraft version has to match the server.',
	},
	noInstances: {
		id: 'app.instance.servers.no-instances',
		defaultMessage: 'You have no instances yet. Create one first.',
	},
	sponsor: {
		id: 'app.instance.servers.sponsor',
		defaultMessage: 'Sponsor server',
	},
})

const serversQuery = useQuery({
	queryKey: ['launcher-servers'],
	queryFn: () => launcherServers(),
	staleTime: 5 * 60 * 1000,
	retry: false,
})

const instancesQuery = useQuery(instanceListQueryOptions())

const servers = computed(() => serversQuery.data.value ?? [])
const instances = computed(() =>
	[...(instancesQuery.data.value ?? [])].sort((a, b) => a.name.localeCompare(b.name)),
)

const pickerModal = ref<InstanceType<typeof NewModal>>()
const selectedServer = ref<LauncherServer | null>(null)
const startingInstanceId = ref<string | null>(null)
const failedIcons = ref<Set<string>>(new Set())

function iconUrl(server: LauncherServer) {
	if (!server.iconUrl || failedIcons.value.has(server.iconUrl)) return null
	return server.iconUrl
}

function markIconFailed(server: LauncherServer) {
	if (!server.iconUrl) return
	failedIcons.value = new Set([...failedIcons.value, server.iconUrl])
}

function initialFor(name: string) {
	return name.trim().slice(0, 1).toUpperCase() || '?'
}

function openPicker(server: LauncherServer) {
	selectedServer.value = server
	pickerModal.value?.show()
}

async function join(instance: GameInstance) {
	const server = selectedServer.value
	if (!server || startingInstanceId.value) return

	startingInstanceId.value = instance.id
	try {
		await start_join_server(instance.id, server.address)
		pickerModal.value?.hide()
	} catch (error) {
		handleError(error)
	} finally {
		startingInstanceId.value = null
	}
}
</script>

<template>
	<div class="flex flex-col gap-4">
		<div>
			<h2 class="m-0 text-xl font-semibold text-contrast">
				{{ formatMessage(messages.heading) }}
			</h2>
			<p class="mt-1 mb-0 text-sm text-secondary">{{ formatMessage(messages.description) }}</p>
		</div>

		<ReadyTransition :pending="serversQuery.isPending.value" :min-duration="0">
			<div v-if="servers.length" class="grid grid-cols-[repeat(auto-fill,minmax(20rem,1fr))] gap-3">
				<article
					v-for="server in servers"
					:key="server.id"
					class="flex gap-3 rounded-[20px] border border-solid border-surface-4 bg-bg-raised p-3"
				>
					<img
						v-if="iconUrl(server)"
						:src="iconUrl(server)!"
						:alt="server.name"
						class="size-12 shrink-0 rounded-[14px] object-cover"
						@error="markIconFailed(server)"
					/>
					<div
						v-else
						class="flex size-12 shrink-0 items-center justify-center rounded-[14px] bg-surface-4 text-lg font-semibold text-contrast"
						aria-hidden="true"
					>
						{{ initialFor(server.name) }}
					</div>

					<div class="flex min-w-0 flex-1 flex-col gap-1">
						<div class="flex min-w-0 items-center gap-2">
							<span
								v-if="server.ingame"
								v-tooltip="formatMessage(messages.sponsor)"
								class="flex size-5 shrink-0 items-center justify-center text-brand"
								:aria-label="formatMessage(messages.sponsor)"
							>
								<StarIcon class="size-4" aria-hidden="true" />
							</span>
							<strong class="truncate text-base font-semibold text-contrast">
								{{ server.name }}
							</strong>
							<span
								v-if="server.tag"
								class="shrink-0 rounded-full bg-surface-4 px-2 py-0.5 text-[0.65rem] font-medium text-secondary"
							>
								{{ server.tag }}
							</span>
						</div>
						<span class="truncate font-mono text-xs text-secondary">{{ server.address }}</span>
						<p v-if="server.description" class="m-0 line-clamp-2 text-xs text-secondary">
							{{ server.description }}
						</p>
						<div class="mt-auto pt-2">
							<Button type="colored" color="brand" size="sm" @click="openPicker(server)">
								<PlayIcon class="size-4" />
								{{ formatMessage(messages.join) }}
							</Button>
						</div>
					</div>
				</article>
			</div>

			<div
				v-else
				class="flex flex-col items-center gap-1 rounded-[20px] border border-dashed border-surface-4 p-8 text-center"
			>
				<strong class="text-base font-semibold text-contrast">
					{{ formatMessage(messages.empty) }}
				</strong>
				<span class="text-sm text-secondary">{{ formatMessage(messages.emptyDescription) }}</span>
			</div>
		</ReadyTransition>

		<NewModal
			ref="pickerModal"
			:header="
				selectedServer
					? formatMessage(messages.pickTitle, { server: selectedServer.name })
					: undefined
			"
		>
			<p class="m-0 mb-4 text-sm text-secondary">{{ formatMessage(messages.pickDescription) }}</p>

			<div v-if="instances.length" class="flex max-h-[50vh] flex-col gap-2 overflow-y-auto">
				<button
					v-for="instance in instances"
					:key="instance.id"
					type="button"
					class="flex items-center gap-3 rounded-[16px] border border-solid border-surface-4 bg-bg-raised p-3 text-left transition-colors hover:bg-surface-3 disabled:opacity-60"
					:disabled="startingInstanceId !== null"
					@click="join(instance)"
				>
					<img
						v-if="getInstanceIconUrl(instance.icon_path)"
						:src="getInstanceIconUrl(instance.icon_path)!"
						:alt="instance.name"
						class="size-10 shrink-0 rounded-[12px] object-cover"
					/>
					<div
						v-else
						class="flex size-10 shrink-0 items-center justify-center rounded-[12px] bg-surface-4 text-base font-semibold text-contrast"
						aria-hidden="true"
					>
						{{ initialFor(instance.name) }}
					</div>
					<div class="flex min-w-0 flex-1 flex-col">
						<strong class="truncate text-sm font-semibold text-contrast">
							{{ instance.name }}
						</strong>
						<span class="truncate text-xs text-secondary">
							{{ instance.loader }} {{ instance.game_version }}
						</span>
					</div>
					<SpinnerIcon
						v-if="startingInstanceId === instance.id"
						class="size-5 shrink-0 animate-spin text-secondary"
					/>
				</button>
			</div>
			<p v-else class="m-0 text-sm text-secondary">{{ formatMessage(messages.noInstances) }}</p>
		</NewModal>
	</div>
</template>
