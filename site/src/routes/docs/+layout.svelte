<script lang="ts">
	import { link } from '#lib/link.ts';
	import { page } from '$app/state';
	import { guide, GUIDES } from '#lib/guides/index.ts';
	import { search } from '#lib/search.ts';
	import type { SearchEntry } from '../search.json/+server.ts';
	import type { LayoutProps } from './$types';

	let { data, children }: LayoutProps = $props();

	const GROUPS = ['Using it', 'Protocol', 'Project'] as const;

	let query = $state('');
	let entries = $state.raw<SearchEntry[]>([]);
	let loading: Promise<void> | undefined;
	let failed = $state(false);
	const hits = $derived(search(entries, query));

	function loadIndex() {
		loading ??= fetch(link('/search.json'))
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
			<span class="visually-hidden">Search the docs</span>
			<input class="search" type="search" placeholder="Search the docs" bind:value={query} onfocus={loadIndex} oninput={loadIndex} />
		</label>
		<nav aria-label="Documentation">
			<p class="group">Guides</p>
			<ul>
				{#each GUIDES as id (id)}
					{@const href = link('/guides/[slug]', { slug: guide('en', id).slug })}
					<li><a {href}>{guide('en', id).title}</a></li>
				{/each}
			</ul>
			{#each GROUPS as group (group)}
				{@const pages = data.pages.filter((p) => p.group === group)}
				{#if pages.length}
					<p class="group">{group}</p>
					<ul>
						{#each pages as item (item.slug)}
							{@const href = link('/docs/[...slug]', { slug: item.slug })}
							<li><a {href} aria-current={page.url.pathname === href ? 'page' : undefined}>{item.title}</a></li>
						{/each}
					</ul>
				{/if}
			{/each}
		</nav>
	</aside>

	<div class="body">
		{#if query.trim().length > 1}
			<h1>Search</h1>
			<p class="lead" role="status">
				{#if failed}The search index could not be loaded. Type again to retry.
				{:else if hits.length === 0}Nothing contains “{query}”.
				{:else}{hits.length} section{hits.length === 1 ? '' : 's'} for “{query}”{/if}
			</p>
			<ul class="hits">
				{#each hits as hit (`${hit.slug}#${hit.id}`)}
					<li>
						<a href={`${link('/docs/[...slug]', { slug: hit.slug })}${hit.id ? `#${hit.id}` : ''}`} onclick={() => (query = '')}>{hit.heading}</a>
						<span>in {hit.page}</span>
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
