<script setup lang="ts">
import { HeartIcon } from '@modrinth/assets'
import { defineMessages, useVIntl } from '@modrinth/ui'

import ServersList from '@/features/servers/servers-list.vue'
import { useRootBreadcrumb } from '@/shared/breadcrumbs'

defineOptions({ name: 'ServersPage' })

const { formatMessage } = useVIntl()
const messages = defineMessages({
	servers: { id: 'app.servers.heading', defaultMessage: 'Servers you can play' },
})

useRootBreadcrumb({
	slot: 'root',
	id: 'servers',
	label: formatMessage(messages.servers),
	to: '/servers',
	visual: { type: 'icon', component: HeartIcon },
})
</script>

<template>
	<div class="box-border h-full p-6">
		<ServersList />
	</div>
</template>
