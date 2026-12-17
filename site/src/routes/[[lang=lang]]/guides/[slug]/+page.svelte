<script lang="ts">
	import Guide from '#lib/guides/Guide.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
</script>

<Guide lang={data.lang} id={data.id} />
