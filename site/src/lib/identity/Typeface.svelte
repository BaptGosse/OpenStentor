<script lang="ts">
	import Inline from '#lib/guides/Inline.svelte';
	import type { BrandCopy } from '#lib/lang/types.ts';
	import { typo } from '#lib/i18n.ts';
	import { language } from '#lib/lang/languages.ts';

	let { text, lang }: { text: BrandCopy['typeface']; lang: string } = $props();

	const level = $derived(`${(-12.5).toLocaleString(language(lang).formats, { minimumFractionDigits: 1 }).replace('-', '−')} ${language(lang).script === 'cyrillic' ? 'дБ' : 'dB'}`);
</script>

<section aria-labelledby="typeface">
	<p class="word" lang="fr" aria-hidden="true">Écho</p>
	<div class="columns">
		<div>
			<h2 id="typeface">{typo(text.title, lang)}</h2>
			<p class="family">Radio Canada</p>
		</div>
		<div class="text">
			<p>{typo(text.text, lang)}</p>
			<p>{typo(text.others, lang)}</p>
			<p><Inline text={text.licence} {lang} /></p>
		</div>
		<p class="figures" aria-hidden="true"><span>00:15:03</span><span>{level}</span></p>
	</div>
</section>

<style>
	section {
		padding: clamp(3rem, 6vw, 5rem) max(var(--gutter), (100% - var(--wide)) / 2) clamp(4.5rem, 10vw, 8rem);
		overflow-x: clip;
	}

	.word {
		max-width: none;
		margin-inline-start: -0.06em;
		font-size: clamp(5rem, 17vw, 13rem);
		font-weight: 700;
		letter-spacing: -0.045em;
		line-height: 0.98;
		white-space: nowrap;
	}

	.columns {
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(0, 1.35fr) auto;
		gap: 2.5rem clamp(2rem, 4vw, 4.5rem);
		align-items: start;
		margin-top: 2.5rem;
	}

	h2 {
		font-size: clamp(1.75rem, 1.3rem + 1.6vw, 2.5rem);
		line-height: 1.08;
	}

	/* The name reads as the second line of the title, at its size. */
	.family {
		margin-top: 0.25rem;
		font-size: clamp(1.75rem, 1.3rem + 1.6vw, 2.5rem);
		font-weight: 700;
		letter-spacing: -0.02em;
		line-height: 1.1;
		white-space: nowrap;
	}

	.text p + p {
		margin-top: 1rem;
	}

	.text {
		color: var(--ink-2);
	}

	.figures {
		display: grid;
		font-size: clamp(2.25rem, 1.6rem + 2vw, 3.5rem);
		font-weight: 700;
		font-variant-numeric: tabular-nums;
		letter-spacing: -0.02em;
		line-height: 1.08;
		white-space: nowrap;
	}

	@media (max-width: 66rem) {
		.columns {
			grid-template-columns: minmax(0, 1fr) minmax(0, 1.35fr);
		}

		.figures {
			grid-column: 1 / -1;
			grid-auto-flow: column;
			justify-content: start;
			gap: 2.5rem;
		}
	}

	@media (max-width: 44rem) {
		.columns {
			grid-template-columns: minmax(0, 1fr);
		}

		.figures {
			grid-auto-flow: row;
			gap: 0;
		}
	}
</style>
