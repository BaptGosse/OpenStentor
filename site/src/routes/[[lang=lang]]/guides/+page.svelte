<script lang="ts">
	import Guides from '#lib/guides/Guides.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
</script>

<Guides lang={data.lang} />
