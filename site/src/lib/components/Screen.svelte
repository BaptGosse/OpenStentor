<script lang="ts">
	import type { ClassValue } from 'svelte/elements';
	import { page } from '$app/state';
	import { generated } from '#lib/generated.ts';
	import { pictureFile, PICTURES, type Picture } from '#lib/screenshots.ts';

	interface Props {
		name: Picture;
		/** What the picture shows. Empty when the text beside it says it. */
		alt: string;
		/** Width on screen, as the browser needs it to choose a file. */
		sizes: string;
		class?: ClassValue;
	}

	let { name, alt, sizes, class: classes }: Props = $props();

	const widths = $derived(PICTURES[name]);
	const lang = $derived(page.data.lang);
	const srcset = $derived(widths.map((width) => `${generated(pictureFile(name, width, lang))} ${width}w`).join(', '));
</script>

<img class={classes} src={generated(pictureFile(name, widths[0], lang))} {srcset} {sizes} {alt} width="1280" height="800" loading="lazy" decoding="async" />
