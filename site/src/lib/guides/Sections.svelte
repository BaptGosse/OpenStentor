<script lang="ts">
	import { typo } from '#lib/i18n.ts';
	import Inline from './Inline.svelte';
	import type { Section } from './types.ts';

	let { sections, lang }: { sections: Section[]; lang: string } = $props();
</script>

{#each sections as section (section.id)}
	<section aria-labelledby={section.id}>
		<h2 id={section.id}>{typo(section.title, lang)}</h2>
		{#each section.blocks as block, index (index)}
			{#if 'p' in block}
				<p><Inline text={block.p} {lang} /></p>
			{:else if 'ul' in block}
				<ul>{#each block.ul as item, i (i)}<li><Inline text={item} {lang} /></li>{/each}</ul>
			{:else if 'ol' in block}
				<ol>{#each block.ol as item, i (i)}<li><Inline text={item} {lang} /></li>{/each}</ol>
			{:else if 'code' in block}
				<pre><code>{block.code}</code></pre>
			{:else if 'note' in block}
				<p class="note"><Inline text={block.note} {lang} /></p>
			{:else}
				<div class="scroll">
					<table>
						<thead>
							<tr>{#each block.table.head as cell (cell)}<th scope="col">{typo(cell, lang)}</th>{/each}</tr>
						</thead>
						<tbody>
							{#each block.table.rows as row, r (r)}
								<tr>
									{#each row as cell, c (c)}
										{#if c === 0}<th scope="row"><Inline text={cell} {lang} /></th>{:else}<td><Inline text={cell} {lang} /></td>{/if}
									{/each}
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{/if}
		{/each}
	</section>
{/each}

<style>
	section {
		margin-top: 3rem;
	}

	section > * + * {
		margin-top: 1rem;
	}

	section > h2 + * {
		margin-top: 1.125rem;
	}

	ul,
	ol {
		max-width: 68ch;
		padding-inline-start: 1.25rem;
	}

	li + li {
		margin-top: 0.5rem;
	}

	table :global(code) {
		white-space: nowrap;
	}

	th[scope='row'] {
		font-weight: 500;
	}

	.note {
		padding: 1rem 1.25rem;
		border-inline-start: 3px solid var(--link);
		border-radius: 4px;
		background: var(--mist);
	}
</style>
