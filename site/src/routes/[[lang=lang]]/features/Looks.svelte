<script lang="ts">
	import Screen from '#lib/components/Screen.svelte';
	import { typo } from '#lib/i18n.ts';
	import type { FeaturesCopy, LookId } from '#lib/lang/types.ts';
	import type { Picture } from '#lib/screenshots.ts';

	let { views, text, lang }: { views: Picture[]; text: FeaturesCopy; lang: string } = $props();

	interface Look {
		name: LookId;
		/** The group of features below that says what works today. */
		group?: string;
		/** What a narrow screen shows of the window, in its own pixels: left, top, width and height. */
		part: [number, number, number, number];
	}

	const LOOKS: Look[] = [
		{
			name: 'pads',
			group: 'smart-pads-all-types',
			part: [562, 78, 500, 456]
		},
		{
			name: 'mixes',
			group: 'faders-and-mixes',
			part: [204, 332, 500, 456]
		},
		{
			name: 'recordings',
			group: 'recording-and-storage',
			part: [210, 152, 532, 588]
		},
		{
			name: 'cuts',
			group: 'recording-and-storage',
			part: [544, 146, 708, 640]
		},
		{
			name: 'computer',
			part: [506, 206, 500, 500]
		},
		{
			name: 'shows',
			group: 'shows-configuration-snapshots',
			part: [546, 78, 590, 588]
		}
	];
	const shown = $derived(LOOKS.filter((look) => views.includes(look.name)));
</script>

{#each shown as { name, group, part: [x, y, w, h] } (name)}
	{@const { title, text: words, alt } = text.looks[name]}
	<section style:--x={x} style:--y={y} style:--w={w} style:--h={h}>
		<div>
			<h2>{typo(title, lang)}</h2>
			<p>{typo(words, lang)}</p>
			{#if group}<p class="today"><a href={`#${group}`}>{text.today}</a></p>{/if}
		</div>
		<figure><Screen {name} alt={typo(alt, lang)} sizes="(min-width: 60rem) max(1040px, 73vw), 160vw" /></figure>
	</section>
{/each}

<style>
	section {
		display: grid;
		gap: 1.75rem;
		margin-top: clamp(4.5rem, 12vw, 6rem);
		overflow: hidden;
	}

	div {
		padding-inline: var(--gutter);
	}

	h2 {
		max-width: 14em;
		font-size: clamp(1.875rem, 1.5rem + 1.6vw, 2.75rem);
		line-height: 1.08;
	}

	p {
		max-width: 34em;
		margin-top: 0.875rem;
		color: var(--ink-2);
		font-size: 1.125rem;
	}

	.today {
		font-size: 1.0625rem;
	}

	/* A narrow screen shows the part that matters, at a size that can be read. The edges of the window cut it. */
	figure {
		position: relative;
		overflow: hidden;
		aspect-ratio: var(--w) / var(--h);
		background: #2a2a2a;
	}

	figure :global(img) {
		position: absolute;
		left: calc(var(--x) / var(--w) * -100%);
		top: calc(var(--y) / var(--h) * -100%);
		width: calc(1280 / var(--w) * 100%);
		max-width: none;
	}

	@media (min-width: 34rem) and (max-width: 59.99rem) {
		figure {
			margin-inline: var(--gutter);
			border-radius: 14px;
		}
	}

	/* A wide one shows the whole page without its navigation, up to the edge of the window. */
	@media (min-width: 60rem) {
		section {
			--edge: max(var(--gutter), (100vw - var(--wide)) / 2);

			grid-template-columns: minmax(0, 20rem) minmax(0, 1fr);
			align-items: center;
			gap: clamp(2.5rem, 4vw, 4.5rem);
			margin-top: 8rem;
			padding-left: var(--edge);
		}

		div {
			padding: 0;
		}

		figure {
			container-type: inline-size;
			display: flex;
			justify-content: flex-start;
			aspect-ratio: auto;
			border-radius: 14px 0 0 14px;
		}

		figure :global(img) {
			--long: max(1040px, 116.8cqw);

			position: static;
			flex: none;
			width: var(--long);
			margin-left: calc(var(--long) * -0.14375);
		}
	}

	/* On one side then on the other, once the whole page fits: its titles are never cut. */
	@media (min-width: 1430px) {
		section:nth-of-type(even) {
			grid-template-columns: minmax(0, 1fr) minmax(0, 20rem);
			padding: 0 var(--edge) 0 0;

			& div {
				order: 1;
			}

			& figure {
				justify-content: flex-end;
				border-radius: 0 14px 14px 0;
			}
		}
	}
</style>
