<script lang="ts">
	import { NAME } from '#lib/brand.ts';
	import Meta from '#lib/components/Meta.svelte';
	import { SOURCE } from '#lib/config.ts';
	import { fill } from '#lib/lang/plural.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const text = $derived(data.words);
	const english = $derived(data.lang === 'en' ? '' : ` (${data.chrome.english})`);
</script>

<Meta title={data.title} description={data.description} />

<article>
	<h1>{data.title}</h1>
	{#if !SOURCE.open}<p class="soon">{fill(text.soon, { name: NAME })}</p>{/if}
	{#if data.contents.length > 2}
		<nav aria-label={text.onThisPage}>
			<ul>
				{#each data.contents as heading (heading.id)}
					<li><a href={`#${heading.id}`}>{heading.text}</a></li>
				{/each}
			</ul>
		</nav>
	{/if}
	<div class="content">
		<!-- eslint-disable-next-line svelte/no-at-html-tags -- rendered from the repository at build time -->
		{@html data.html}
	</div>
	{#if SOURCE.file(data.file)}<p class="edit"><a href={SOURCE.file(data.file)}>{fill(text.repository, { file: data.file })}</a>{english}</p>{/if}
</article>

<style>
	.soon {
		color: var(--ink-2);
	}

	nav ul {
		columns: 2 16rem;
		margin: 1.5rem 0 0;
		padding: 1.125rem 1.375rem;
		border-radius: 14px;
		background: var(--mist);
		list-style: none;
		font-size: 0.9375rem;
	}

	nav li {
		padding-block: 0.125rem;
	}

	.content {
		margin-top: 1.5rem;
	}

	.content :global {
		p,
		li {
			overflow-wrap: anywhere;
		}

		> * + * {
			margin-top: 1rem;
		}

		h2 {
			margin-top: 3rem;
		}

		h3 {
			margin-top: 2rem;
		}

		h2 a,
		h3 a,
		h4 a {
			color: inherit;
			text-decoration: none;
		}

		h2 a:hover,
		h3 a:hover,
		h4 a:hover {
			text-decoration: underline;
		}

		ul,
		ol {
			max-width: 68ch;
			padding-inline-start: 1.25rem;
		}

		li + li {
			margin-top: 0.25rem;
		}

		blockquote {
			margin-inline: 0;
			padding-inline-start: 1rem;
			border-inline-start: 3px solid var(--line);
			color: var(--ink-2);
		}

		td {
			min-width: 7rem;
		}
	}

	.edit {
		margin-top: 3rem;
		padding-top: 1rem;
		border-top: 1px solid var(--line);
		font-size: 0.9375rem;
		color: var(--ink-2);
	}
</style>
