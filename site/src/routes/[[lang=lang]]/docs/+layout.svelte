<script lang="ts">
	import { search } from '#lib/search.ts';
	import { docPath, searchPath } from '#lib/lang/paths.ts';
	import { ownHref } from '#lib/lang/here.ts';
	import { href as place } from '#lib/lang/resolve.ts';
	import { fill, forms } from '#lib/lang/plural.ts';
	import type { SearchEntry } from '../search.json/+server.ts';
	import type { LayoutProps } from './$types';

	let { data, children }: LayoutProps = $props();

	const text = $derived(data.words);
	let query = $state('');
	let entries = $state.raw<SearchEntry[]>([]);
	let loading: Promise<void> | undefined;
	let failed = $state(false);
	const hits = $derived(search(entries, query));

	function loadIndex() {
		loading ??= fetch(place(searchPath(data.lang)))
			.then((response) => response.json())
			.then((list: SearchEntry[]) => {
				entries = list;
				failed = false;
			})
			.catch(() => {
				failed = true;
				loading = undefined;
			});
	}
</script>

<div class="page docs">
	<aside>
		<label class="finder">
			<span class="visually-hidden">{text.search}</span>
			<input class="search" type="search" placeholder={text.search} bind:value={query} onfocus={loadIndex} oninput={loadIndex} />
		</label>
		<nav aria-label={text.navigation}>
			<p class="group">{text.guides}</p>
			<ul>
				{#each data.guideList as item (item.id)}
					<li><a href={place(item.path)}>{item.title}</a></li>
				{/each}
			</ul>
			<p class="group">{text.using}</p>
			<ul>
				{#each data.pages as item (item.slug)}
					{@const href = place(docPath(data.lang, item.slug))}
					<li><a {href} aria-current={ownHref() === href ? 'page' : undefined}>{item.title}</a></li>
				{/each}
			</ul>
		</nav>
	</aside>

	<div class="body">
		{#if query.trim().length > 1}
			<h1>{text.results.title}</h1>
			<p class="lead" role="status">
				{#if failed}{text.results.failed}
				{:else if hits.length === 0}{fill(text.results.none, { query })}
				{:else}{fill(forms(data.lang, hits.length, text.results.found), { query })}{/if}
			</p>
			<ul class="hits">
				{#each hits as hit (`${hit.slug}#${hit.id}`)}
					<li>
						<a href={`${place(hit.path ?? docPath(data.lang, hit.slug))}${hit.id ? `#${hit.id}` : ''}`} onclick={() => (query = '')}>{hit.heading}</a>
						<span>{fill(text.results.in, { page: hit.page })}</span>
						<p>{hit.excerpt}</p>
					</li>
				{/each}
			</ul>
		{:else}
			{@render children()}
		{/if}
	</div>
</div>

<style>
	.docs {
		display: grid;
		grid-template-columns: 15rem minmax(0, 1fr);
		gap: 2rem clamp(2rem, 5vw, 5rem);
		align-items: start;
	}

	aside {
		position: sticky;
		top: calc(var(--bar) + 2rem);
	}

	aside .group {
		margin-top: calc(var(--bar) + 2rem);
		font-size: 0.9375rem;
		font-weight: 700;
	}

	ul {
		margin: 0.25rem 0 0;
		padding: 0;
		list-style: none;
	}

	aside a {
		display: block;
		padding: 0.3125rem 0;
		color: var(--ink-2);
		text-decoration: none;
	}

	aside a:hover {
		color: var(--ink);
	}

	aside a[aria-current] {
		color: var(--ink);
		font-weight: 600;
	}

	.hits li {
		padding-block: 0.875rem;
		border-bottom: 1px solid var(--line);
	}

	.hits a {
		font-weight: 600;
	}

	.hits span,
	.hits p {
		color: var(--ink-2);
		font-size: 0.9375rem;
	}

	@media (max-width: 60rem) {
		.docs {
			grid-template-columns: minmax(0, 1fr);
		}

		aside {
			position: static;
			padding-bottom: 1.5rem;
			border-bottom: 1px solid var(--line);
		}

		aside .group {
			margin-top: 1rem;
		}

		aside ul {
			display: flex;
			flex-wrap: wrap;
			gap: 0 1.25rem;
		}

		aside a[aria-current] {
			text-decoration: underline;
		}
	}
</style>
