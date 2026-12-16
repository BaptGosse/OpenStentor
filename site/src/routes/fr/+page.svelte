<script lang="ts">
	import Home from '#lib/home/Home.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
</script>

<Home lang="fr" {...data} />
