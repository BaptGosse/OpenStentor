<script lang="ts">
	import Choice from '#lib/components/Choice.svelte';
	import FeatureMark from '#lib/components/FeatureMark.svelte';
	import Meta from '#lib/components/Meta.svelte';
	import { STATE_LABELS, STATES, type Feature, type FeatureState } from '#lib/parity.ts';
	import { plural } from '#lib/format.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	let filter = $state<FeatureState | 'all'>('all');
	let query = $state('');

	const all = $derived(data.groups.flatMap((g) => g.features));
	const options = $derived([
		{ value: 'all' as const, label: 'All', count: all.length },
		...STATES.map((s) => ({ value: s, label: STATE_LABELS[s], count: all.filter((f) => f.state === s).length }))
	]);
	const words = $derived(query.toLowerCase().split(/\s+/).filter(Boolean));
	const keep = (feature: Feature) =>
		(filter === 'all' || feature.state === filter) &&
		words.every((w) => `${feature.name} ${feature.notes}`.toLowerCase().includes(w));
	const groups = $derived(data.groups.map((g) => ({ ...g, features: g.features.filter(keep) })).filter((g) => g.features.length));
	const shown = $derived(groups.reduce((n, g) => n + g.features.length, 0));

	const WHERE: Record<string, string> = {
		console: 'Only on the console',
		app: 'Only in the official application',
		none: 'In neither the console nor the official application'
	};

	function origin(feature: Feature): string {
		const since = /^\d/.test(feature.since) && feature.since !== '1.0.0' ? `firmware ${feature.since}` : '';
		return [WHERE[feature.where], since].filter(Boolean).join(', ').replace(/^./, (c) => c.toUpperCase());
	}
</script>

<Meta title="Features" description="What the RØDECaster Pro II can do, and how much of it OpenCaster covers today." />

<div class="page">
	<h1>Features</h1>
	<p class="lead">
		Everything RØDE documents for the RØDECaster Pro II, and where OpenCaster stands on each point. “Simulator” means the feature
		works with the built-in simulated console and has yet to be confirmed on a real one. “Console only”
		means there is nothing for a computer to do.
	</p>

	<div class="filters">
		<Choice legend="State" {options} bind:value={filter} />
		<label class="find">
			<span class="visually-hidden">Search the features</span>
			<input class="search" type="search" placeholder="Search the features" bind:value={query} />
		</label>
		<p class="shown" role="status">{filter === 'all' && !query ? '' : `${plural(shown, 'feature')} shown`}</p>
	</div>

	{#each groups as group (group.id)}
		<section aria-labelledby={group.id}>
			<h2 id={group.id}>{group.title}</h2>
			<table>
				<thead class="visually-hidden">
					<tr><th scope="col">Feature</th><th scope="col">State in OpenCaster</th><th scope="col">Notes</th></tr>
				</thead>
				<tbody>
					{#each group.features as feature (feature.name)}
						<tr>
							<th scope="row">
								<!-- eslint-disable-next-line svelte/no-at-html-tags -- rendered from the repository at build time -->
								{@html feature.name}
								{#if origin(feature)}<small>{origin(feature)}</small>{/if}
							</th>
							<td>
								<span class="state">
									<FeatureMark state={feature.state} />
									<span>{STATE_LABELS[feature.state]}{#if feature.simulated}<small>Simulator</small>{/if}</span>
								</span>
							</td>
							<!-- eslint-disable-next-line svelte/no-at-html-tags -- rendered from the repository at build time -->
							<td class="notes">{@html feature.notes}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</section>
	{:else}
		<p class="nothing">No feature matches. Remove a word or choose “All”.</p>
	{/each}

	{#if data.notReproduced}
		<section>
			<h2>Left out on purpose</h2>
			<!-- eslint-disable-next-line svelte/no-at-html-tags -- rendered from the repository at build time -->
			<p class="lead">{@html data.notReproduced}</p>
		</section>
	{/if}
</div>

<style>
	.filters {
		margin-top: 2rem;
	}

	.find {
		flex: 0 1 18rem;
	}

	.shown {
		font-size: 0.9375rem;
		color: var(--ink-2);
	}

	section {
		margin-top: 3rem;
	}

	h2 {
		padding-bottom: 0.625rem;
		border-bottom: 2px solid var(--ink);
		font-size: 1.375rem;
	}

	table {
		table-layout: fixed;
	}

	tbody th {
		width: 45%;
		font-weight: 500;
	}

	small {
		display: block;
		font-size: 0.8125rem;
		font-weight: 400;
		color: var(--ink-2);
	}

	.state {
		display: flex;
		gap: 0.5rem;
		white-space: nowrap;
	}

	.state :global(svg) {
		margin-top: 0.2rem;
	}

	.notes {
		width: 38%;
		color: var(--ink-2);
	}

	.nothing {
		margin-top: 3rem;
	}

	@media (max-width: 46rem) {
		tbody tr {
			display: grid;
			grid-template-columns: minmax(0, 1fr) auto;
			padding-block: 0.625rem;
			border-bottom: 1px solid var(--line);
		}

		tbody th,
		.notes {
			width: auto;
		}

		tbody th,
		td {
			padding: 0 0 0.125rem;
			border: 0;
		}

		.state {
			padding-inline-start: 1rem;
		}

		.notes:empty {
			display: none;
		}

		.notes {
			grid-column: 1 / -1;
			font-size: 0.875rem;
		}
	}
</style>
