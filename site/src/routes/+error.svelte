<script lang="ts">
	import { page } from '$app/state';
	import { link } from '#lib/link.ts';
</script>

<div class="page">
	<h1>{page.status === 404 ? 'This page does not exist' : 'This page could not be displayed'}</h1>
	<p class="lead"><a href={link('/')}>Go to the home page</a></p>
</div>
