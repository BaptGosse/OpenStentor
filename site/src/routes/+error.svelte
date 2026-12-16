<script lang="ts">
	import { page } from '$app/state';
	import { resolve } from '$app/paths';
</script>

<div class="page">
	<h1>{page.status === 404 ? 'This page does not exist' : 'This page could not be displayed'}</h1>
	<p class="lead"><a href={resolve('/')}>Go to the home page</a></p>
</div>
