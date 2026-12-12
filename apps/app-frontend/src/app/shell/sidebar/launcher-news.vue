<script setup lang="ts">
import { MegaphoneIcon } from '@modrinth/assets'
import { defineMessages, ReadyTransition, useVIntl } from '@modrinth/ui'
import { useQuery } from '@tanstack/vue-query'
import { computed, ref } from 'vue'

import { launcherNews } from '@/platform/app-lib/blockium-content/commands'

const { formatMessage } = useVIntl()

const messages = defineMessages({
	title: {
		id: 'app.sidebar.news.title',
		defaultMessage: 'News',
	},
	empty: {
		id: 'app.sidebar.news.empty',
		defaultMessage: 'No news yet.',
	},
})

const newsQuery = useQuery({
	queryKey: ['launcher-news'],
	queryFn: () => launcherNews(),
	staleTime: 5 * 60 * 1000,
	retry: false,
})

const news = computed(() => newsQuery.data.value ?? [])
const expanded = ref<number | null>(null)

function toggle(id: number) {
	expanded.value = expanded.value === id ? null : id
}

function formatDate(seconds: number) {
	if (!seconds) return ''
	return new Date(seconds * 1000).toLocaleDateString('tr-TR', {
		day: 'numeric',
		month: 'long',
	})
}
</script>

<template>
	<div class="p-4 border-0 border-t-[1px] border-[--brand-gradient-border] border-solid">
		<h3 class="text-base text-primary font-medium m-0 mb-3 flex items-center gap-2">
			<MegaphoneIcon class="size-4" />
			{{ formatMessage(messages.title) }}
		</h3>
		<ReadyTransition :pending="newsQuery.isLoading.value" :min-duration="0">
			<div v-if="news.length" class="flex flex-col gap-2">
				<button
					v-for="item in news"
					:key="item.id"
					type="button"
					class="w-full rounded-lg border border-solid border-[--brand-gradient-border] bg-transparent p-3 text-left transition-colors hover:bg-button-bg"
					@click="toggle(item.id)"
				>
					<div class="flex items-start justify-between gap-2">
						<strong class="text-sm font-semibold text-primary">{{ item.title }}</strong>
						<span
							v-if="item.badge"
							class="shrink-0 rounded-full bg-button-bg px-2 py-0.5 text-[0.65rem] font-medium text-secondary"
						>
							{{ item.badge }}
						</span>
					</div>
					<p
						class="mt-1 mb-0 text-xs text-secondary"
						:class="expanded === item.id ? '' : 'line-clamp-2'"
					>
						{{ item.body }}
					</p>
					<span class="mt-1 block text-[0.65rem] text-secondary opacity-70">
						{{ formatDate(item.createdAt) }}
					</span>
				</button>
			</div>
			<p v-else class="m-0 text-xs text-secondary">{{ formatMessage(messages.empty) }}</p>
		</ReadyTransition>
	</div>
</template>
