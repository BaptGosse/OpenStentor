<script lang="ts">
	import { resolve } from '$app/paths';
	import Install from '#lib/components/Install.svelte';
	import Meta from '#lib/components/Meta.svelte';
	import { REPOSITORY_URL } from '#lib/config.ts';
	import { formatDate, formatSize } from '#lib/format.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
</script>

<Meta title="Downloads" description="Packages of OpenCaster for Linux, and how to build it from source." />

<div class="page">
	<h1>Downloads</h1>

	{#if data.release}
		<p class="lead">
			Version {data.release.version}, released on {formatDate(data.release.date)}.
			<a href={data.release.url}>Release notes</a>
		</p>
		{#each data.release.groups as group (group.title)}
			<h2>{group.title}</h2>
			<table>
				<thead><tr><th scope="col">File</th><th scope="col">Size</th><th scope="col">SHA-256</th></tr></thead>
				<tbody>
					{#each group.assets as asset (asset.name)}
						<tr>
							<td><a href={asset.url} rel="external">{asset.name}</a></td>
							<td class="size">{formatSize(asset.size)}</td>
							<td>{#if asset.sha256}<code>{asset.sha256}</code>{:else}See the release notes{/if}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		{/each}
	{:else if data.status === 'none'}
		<p class="lead">
			No version has been released yet. The first packages will be for Fedora, Debian and Ubuntu, with an AppImage for other
			distributions. Until then, OpenCaster builds from source in a few minutes.
		</p>
	{:else}
		<p class="lead">
			GitHub did not answer when this page was built, so the packages are not listed here. Look at the
			<a href={`${REPOSITORY_URL}/releases`}>releases on GitHub</a>.
		</p>
	{/if}

	<h2>Build from source</h2>
	<div class="source"><Install options={data.source} /></div>

	<p class="after">
		Connecting a console also needs the freeze protection, a kernel parameter explained in the
		<a href={resolve('/docs/[...slug]', { slug: data.installDoc })}>installation guide</a>. <code>opencaster --demo</code> runs
		without it.
	</p>
</div>

<style>
	h2 {
		margin: 3rem 0 0.75rem;
		font-size: 1.375rem;
	}

	.source {
		max-width: 56rem;
	}

	.size {
		white-space: nowrap;
		font-variant-numeric: tabular-nums;
	}

	.after {
		margin-top: 2rem;
	}

	@media (max-width: 46rem) {
		td:last-child,
		th:last-child {
			display: none;
		}
	}
</style>
