<script lang="ts">
	import type { BrandCopy } from '#lib/lang/types.ts';
	import { typo } from '#lib/i18n.ts';
	import { ASIDE, LINE, type AsideId } from './sketches.ts';

	let { text, lang }: { text: BrandCopy['aside']; lang: string } = $props();

	const sheet = $derived((Object.entries(ASIDE) as [AsideId, string][]).map(([id, src]) => ({ id, src, name: text.names[id] })));
</script>

<section aria-labelledby="aside">
	<h2 id="aside">{typo(text.title, lang)}</h2>
	<p>{typo(text.text, lang)}</p>
	<ul>
		<li class="kept">
			<img src={LINE.mark} alt="" width="320" height="320" />
			<span>{typo(text.kept, lang)}</span>
		</li>
		{#each sheet as { id, src, name } (id)}
			<li>
				<!-- The size of a tab and of a small icon, as on the sheets they were drawn on. -->
				<span class="sizes"><img {src} alt="" width="104" height="104" /><img {src} alt="" width="32" height="32" /><img {src} alt="" width="16" height="16" /></span>
				<span>{typo(name, lang)}</span>
			</li>
		{/each}
	</ul>
</section>

<style>
	section {
		padding: clamp(4.5rem, 10vw, 8rem) max(var(--gutter), (100% - var(--wide)) / 2);
		background: var(--mist);
	}

	h2 {
		font-size: clamp(2rem, 1.4rem + 2.2vw, 3.25rem);
		line-height: 1.05;
	}

	p {
		margin-top: 1.125rem;
		max-width: 40em;
		color: var(--ink-2);
		font-size: 1.1875rem;
	}

	/* One sheet of paper, the same in a dark page: the drawings were made on it. */
	ul {
		display: grid;
		grid-template-columns: 1.5fr repeat(3, 1fr);
		gap: 3rem clamp(1.5rem, 3vw, 3rem);
		margin: 3rem 0 0;
		padding: clamp(1.5rem, 4vw, 3.5rem);
		background: #fff;
		color: var(--os-ink);
		list-style: none;
	}

	li {
		display: flex;
		flex-direction: column;
		gap: 1rem;
		font-size: 0.9375rem;
		line-height: 1.35;
	}

	.kept {
		grid-row: span 2;
		justify-content: center;
		padding-inline-end: clamp(0rem, 2vw, 2rem);
		font-size: 1.0625rem;
		font-weight: 600;
	}

	.kept img {
		width: 100%;
	}

	.sizes {
		display: flex;
		align-items: flex-end;
		gap: 0.75rem;
	}

	.sizes img {
		flex: none;
	}

	@media (max-width: 60rem) {
		ul {
			grid-template-columns: repeat(3, 1fr);
		}

		.kept {
			grid-row: auto;
			grid-column: 1 / -1;
			flex-direction: row;
			justify-content: flex-start;
			align-items: center;
			gap: 1.5rem;
			padding: 0;
		}

		.kept img {
			width: min(16rem, 48%);
		}
	}

	@media (max-width: 40rem) {
		ul {
			grid-template-columns: repeat(2, 1fr);
			gap: 2rem 1rem;
		}

		.sizes {
			gap: 0.5rem;
		}

		.sizes img:first-child {
			width: 5rem;
			height: 5rem;
		}
	}
</style>
