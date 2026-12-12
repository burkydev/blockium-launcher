<script setup lang="ts">
import { computed } from 'vue'

const emit = defineEmits<{
	(e: 'select'): void
}>()

const props = withDefaults(
	defineProps<{
		name: string | undefined
		id: string
		texture: string
		isEquipped?: boolean
		selected?: boolean
		faded?: boolean
		/** Texture size and the visible region, in texture pixels. */
		textureWidth?: number | null
		textureHeight?: number | null
		crop?: { x: number; y: number; w: number; h: number } | null
	}>(),
	{
		isEquipped: false,
		selected: undefined,
		faded: false,
		textureWidth: null,
		textureHeight: null,
		crop: null,
	},
)

const highlighted = computed(() => props.selected ?? props.isEquipped)

// Mirrors blockium-web/public/assets/js/capes.js so the launcher, the website
// and the admin editor all show the same crop. The region is fitted into the
// 10:16 frame without stretching and centred, so a 10:16 region fills it.
const imageStyle = computed(() => {
	const crop = props.crop
	const width = props.textureWidth
	const height = props.textureHeight
	if (!crop || !width || !height || crop.w <= 0 || crop.h <= 0) return undefined

	const frameHeight = 16 / 10
	const w = Math.min(Math.max(crop.w, 1), width)
	const h = Math.min(Math.max(crop.h, 1), height)
	const x = Math.min(Math.max(crop.x, 0), width - w)
	const y = Math.min(Math.max(crop.y, 0), height - h)

	const scale = Math.min(1 / w, frameHeight / h)
	const offsetX = (1 - w * scale) / 2 - x * scale
	const offsetY = (frameHeight - h * scale) / 2 - y * scale

	return {
		width: `${width * scale * 100}%`,
		height: `${((height * scale) / frameHeight) * 100}%`,
		left: `${offsetX * 100}%`,
		top: `${((offsetY / frameHeight) * 100).toString()}%`,
		scale: '1',
		transformOrigin: '0 0',
	}
})
</script>

<template>
	<button
		v-tooltip="name"
		class="block border-0 m-0 p-0 bg-transparent group cursor-pointer"
		@click="emit('select')"
	>
		<span
			:class="
				highlighted
					? `bg-brand highlighted-outer-glow`
					: `bg-button-bg brightness-95 group-hover:brightness-100`
			"
			class="relative block p-[3px] rounded-lg border-0 group-active:scale-95 transition-all"
		>
			<span
				class="block magical-cape-transform rounded-[5px]"
				:class="{
					'highlighted-inner-shadow': highlighted,
					'brightness-[0.3] contrast-[0.8]': faded,
				}"
			>
				<img
					:src="texture"
					alt=""
					:class="{ 'cape-crop-is-custom': imageStyle }"
					:style="imageStyle"
				/>
			</span>
			<span
				v-if="$slots.default || $slots.icon"
				class="p-4 absolute inset-0 flex items-center justify-center text-primary font-medium"
			>
				<span class="mb-1">
					<slot name="icon"></slot>
				</span>
				<span class="text-xs">
					<slot></slot>
				</span>
			</span>
		</span>
	</button>
</template>
<style lang="scss" scoped>
.magical-cape-transform {
	aspect-ratio: 10 / 16;
	position: relative;
	overflow: hidden;
	box-sizing: content-box;
	width: 60px;
	min-height: 96px;
}

.magical-cape-transform img {
	position: absolute;
	object-fit: cover;
	image-rendering: pixelated;

	// scales image up so that the target area of the texture (10x16) is 100% of the container
	width: calc(64 / 10 * 100%);
	height: calc(32 / 16 * 100%);

	// offsets the image so that the target area is in the container
	left: calc(1 / 10 * -100%);
	top: calc(1 / 16 * -100%);

	// scale the image up a little bit to avoid edges from the surrounding texture due to rounding
	scale: 1.01;
	transform-origin: calc(10 / 2 / 64 * 100%) calc(16 / 2 / 32 * 100%);
}

// The server-stored crop wins when present; the rules above stay as the
// fallback for older textures that predate the crop fields.
.magical-cape-transform img.cape-crop-is-custom {
	object-fit: fill;
	scale: 1;
	transform-origin: 0 0;
}

.highlighted-inner-shadow::before {
	content: '';
	position: absolute;
	inset: 0;
	box-shadow: inset 0 0 4px 4px rgba(0, 0, 0, 0.4);
	z-index: 2;
}

@supports (background-color: color-mix(in srgb, transparent, transparent)) {
	.highlighted-glow::before {
		box-shadow: inset 0 0 2px 4px color-mix(in srgb, var(--color-brand), transparent 10%);
	}
}
</style>
