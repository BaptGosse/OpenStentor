<script lang="ts">
	import Legal from '#lib/legal/Legal.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
</script>

<Legal lang={data.lang} page={data.notice} />
