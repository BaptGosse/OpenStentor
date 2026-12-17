<script lang="ts">
	import { page } from '$app/state';
	import { homePath } from '#lib/lang/paths.ts';
	import { href } from '#lib/lang/resolve.ts';

	const errors = $derived(page.data.chrome?.errors);
	const lang = $derived(page.data.lang ?? 'en');
</script>

{#if errors}
	<div class="page">
		<h1>{page.status === 404 ? errors.missing.title : errors.failed}</h1>
		<p class="lead"><a href={href(homePath(lang))}>{errors.home}</a></p>
	</div>
{:else}
	<div class="page">
		<h1>{page.status === 404 ? 'This page does not exist' : 'This page could not be displayed'}</h1>
	</div>
{/if}
