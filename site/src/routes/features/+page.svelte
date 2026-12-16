<script lang="ts">
	import { COMPATIBLE, NAME } from '#lib/brand.ts';
	import Choice from '#lib/components/Choice.svelte';
	import FeatureMark from '#lib/components/FeatureMark.svelte';
	import Looks from './Looks.svelte';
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

	function origin(feature: Feature): string {
		const since = /^\d/.test(feature.since) && feature.since !== '1.0.0' ? `firmware ${feature.since}` : '';
		return [feature.where === 'console' ? 'On the console itself' : '', since].filter(Boolean).join(', ').replace(/^./, (c) => c.toUpperCase());
	}
</script>

<Meta title={`${NAME} features for the ${COMPATIBLE}`} description={`Every feature of the ${COMPATIBLE}, with what ${NAME} covers today, what it does in tests only and what stays on the console.`} />

<div class="page">
	<h1>Features</h1>
	<p class="lead">
		What the console can do, and where {NAME} stands on each point. “Simulator” means the feature
		works with the built-in simulated console and has yet to be confirmed on a real one. “Console only”
		means there is nothing for a computer to do.
	</p>

</div>

<Looks views={data.views} />

<div class="page">
	<h2 class="title" id="points">Point by point</h2>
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
					<tr><th scope="col">Feature</th><th scope="col">State in {NAME}</th><th scope="col">Notes</th></tr>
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
	.page:first-of-type {
		padding-bottom: 0;
	}

	.title {
		margin: 0;
		font-size: clamp(2rem, 1.4rem + 2.2vw, 3rem);
	}

	.filters {
		margin-top: 1.5rem;
	}

	.find {
		flex: 0 1 18rem;
	}

	.shown {
		font-size: 0.9375rem;
		color: var(--ink-2);
	}

	section {
		margin-top: 4.5rem;
	}

	h2 {
		margin-bottom: 1.25rem;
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
