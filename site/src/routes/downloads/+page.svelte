<script lang="ts">
	import type { Attachment } from 'svelte/attachments';
	import Meta from '#lib/components/Meta.svelte';
	import { NAME } from '#lib/brand.ts';
	import { formatDate, formatSize } from '#lib/format.ts';
	import Downloads from '#lib/home/Downloads.svelte';
	import { Machine } from '#lib/home/machine.svelte.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	// svelte-ignore state_referenced_locally
	const machine = new Machine(data.release);
	const look: Attachment = () => void machine.look();
</script>

<Meta title={`${NAME} downloads for Linux`} description={`Download ${NAME}, free and open source, for each Linux distribution and processor, with checksums. Windows and macOS are in preparation.`} />

<div {@attach look}>
	<Downloads {machine} lang="en" level={1} />

	{#if data.release.status === 'released'}
		{@const { version, date, url } = data.release.release}
		<div class="files">
			<h2>Every file</h2>
			<p>Version {version}, released on {formatDate(date)}. <a href={url}>Release notes</a></p>
			{#each data.groups as group (group.title)}
				<h3>{group.title}</h3>
				<table>
					<thead class="visually-hidden"><tr><th scope="col">File</th><th scope="col">Size</th><th scope="col">SHA-256</th></tr></thead>
					<tbody>
						{#each group.assets as asset (asset.name)}
							<tr>
								<td><a href={asset.url} rel="external">{asset.name}</a></td>
								<td class="size">{formatSize(asset.size)}</td>
								<td class="sum">{#if asset.sha256}<code>{asset.sha256}</code>{/if}</td>
							</tr>
						{/each}
					</tbody>
				</table>
			{/each}
		</div>
	{/if}
</div>

<style>
	.files {
		max-width: calc(var(--wide) + 2 * var(--gutter));
		margin-inline: auto;
		padding: 0 var(--gutter) 7rem;
	}

	.files p {
		margin-top: 0.5rem;
		color: var(--ink-2);
	}

	h3 {
		margin: 2.5rem 0 0.5rem;
	}

	.size {
		white-space: nowrap;
		font-variant-numeric: tabular-nums;
	}

	.sum {
		color: var(--ink-2);
	}

	@media (max-width: 46rem) {
		.sum {
			display: none;
		}
	}
</style>
