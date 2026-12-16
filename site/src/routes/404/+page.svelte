<script lang="ts">
	import { resolve } from '$app/paths';
</script>

<svelte:head>
	<title>Page not found | OpenCaster</title>
	<meta name="robots" content="noindex" />
</svelte:head>

<div class="page">
	<h1>This page does not exist</h1>
	<p class="lead">It may have moved with a new version of the documentation. Look for it in the <a href={resolve('/docs')}>docs</a>, or start again from the <a href={resolve('/')}>home page</a>.</p>
</div>
