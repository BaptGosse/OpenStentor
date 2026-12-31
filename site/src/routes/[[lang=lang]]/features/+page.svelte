<script lang="ts">
	import Choice from '#lib/components/Choice.svelte';
	import FeatureMark from '#lib/components/FeatureMark.svelte';
	import Looks from './Looks.svelte';
	import Meta from '#lib/components/Meta.svelte';
	import { typo } from '#lib/i18n.ts';
	import { forms } from '#lib/lang/plural.ts';
	import { STATES, type Feature, type FeatureState } from '#lib/parity.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const text = $derived(data.features);
	let filter = $state<FeatureState | 'all'>('all');
	let query = $state('');

	const all = $derived(data.groups.flatMap((g) => g.features));
	const options = $derived([
		{ value: 'all' as const, label: text.all, count: all.length },
		...STATES.map((s) => ({ value: s, label: text.states[s], count: all.filter((f) => f.state === s).length }))
	]);
	const words = $derived(query.toLowerCase().split(/\s+/).filter(Boolean));
	const keep = (feature: Feature) =>
		(filter === 'all' || feature.state === filter) &&
		words.every((w) => `${feature.name} ${text.states[feature.state]} ${feature.simulated ? text.simulator : ''} ${feature.origin} ${feature.notes}`.toLowerCase().includes(w));
	const groups = $derived(data.groups.map((g) => ({ ...g, features: g.features.filter(keep) })).filter((g) => g.features.length));
	const shown = $derived(groups.reduce((n, g) => n + g.features.length, 0));
</script>

<Meta title={text.title} description={text.description} />

<div class="page">
	<h1>{text.heading}</h1>
	<p class="lead">{typo(text.lead, data.lang)}</p>

</div>

<Looks views={data.views} {text} lang={data.lang} />

<div class="page">
	<h2 class="title" id="points">{text.point}</h2>
	<div class="filters">
		<Choice legend={text.state} {options} bind:value={filter} />
		<label class="find">
			<span class="visually-hidden">{text.search}</span>
			<input class="search" type="search" placeholder={text.search} bind:value={query} />
		</label>
		<p class="shown" role="status">{filter === 'all' && !query ? '' : forms(data.lang, shown, text.shown)}</p>
	</div>

	{#each groups as group (group.id)}
		<section aria-labelledby={group.id}>
			<h2 id={group.id}>{group.title}</h2>
			<table>
				<thead class="visually-hidden">
					<tr><th scope="col">{text.feature}</th><th scope="col">{text.stateIn}</th><th scope="col">{text.notes}</th></tr>
				</thead>
				<tbody>
					{#each group.features as feature (feature.name)}
						<tr>
							<th scope="row">
								<!-- eslint-disable-next-line svelte/no-at-html-tags -- rendered from the repository at build time -->
								{@html feature.name}
								{#if feature.origin}<small>{feature.origin}</small>{/if}
							</th>
							<td>
								<span class="state">
									<FeatureMark state={feature.state} />
									<span>{text.states[feature.state]}{#if feature.simulated}<small>{text.simulator}</small>{/if}</span>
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
		<p class="nothing">{text.nothing}</p>
	{/each}

	{#if data.notReproduced}
		<section>
			<h2>{text.leftOut}</h2>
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
