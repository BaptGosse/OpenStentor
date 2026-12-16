<script lang="ts">
	import Screen from '#lib/components/Screen.svelte';
	import type { Picture } from '#lib/screenshots.ts';

	let { views }: { views: Picture[] } = $props();

	interface Look {
		name: Picture;
		title: string;
		text: string;
		/** What the picture shows. */
		alt: string;
		/** The group of features below that says what works today. */
		group?: string;
		/** What a narrow screen shows of the window, in its own pixels: left, top, width and height. */
		part: [number, number, number, number];
	}

	const LOOKS: Look[] = [
		{
			name: 'pads',
			title: 'Shape every sound.',
			text: 'Cut the silence, fade in, fade out, and choose what a press does. The pads are where your fingers expect them, with the colours of the console.',
			alt: 'The Pads page: the eight coloured pads of a bank, and the waveform of “Applause” with its trim handles and its fades.',
			group: 'smart-pads-all-types',
			part: [562, 78, 500, 456]
		},
		{
			name: 'mixes',
			title: 'Ask what they should hear.',
			text: 'Pick an output, then set its mix. An outlined cap follows its fader. A white one has a level of its own, for these ears only.',
			alt: 'The Mixes page: the headphones, speakers and calls at the top, and one fader for each source that “Headphones 2” hears.',
			group: 'faders-and-mixes',
			part: [204, 332, 500, 456]
		},
		{
			name: 'recordings',
			title: 'See that it is recording.',
			text: 'The time, large, in a ring that counts the seconds, and how many hours the card still has. Tick the recordings you want and copy them.',
			alt: 'The Recordings page: a red ring around the time, 47:12, with Stop and Marker, and the list of the recordings on the card.',
			group: 'recording-and-storage',
			part: [210, 152, 532, 588]
		},
		{
			name: 'computer',
			title: 'Put each application on a fader.',
			text: 'Drag the music, the game or the call to the fader you want it on. Each one keeps a volume of its own. For Linux, with PipeWire.',
			alt: 'The Computer page: one strip for each fader, and the music application being dragged to the Music strip.',
			part: [506, 206, 500, 500]
		},
		{
			name: 'shows',
			title: 'Look at a show before you bring it back.',
			text: 'Every show is drawn as the console would be. Compare it with what you have now, then restore it.',
			alt: 'The Shows page: two saved shows, and a drawing of the console as “Solo” would set it.',
			group: 'shows-configuration-snapshots',
			part: [546, 78, 590, 588]
		}
	];
	const shown = $derived(LOOKS.filter((look) => views.includes(look.name)));
</script>

{#each shown as { name, title, text, alt, group, part: [x, y, w, h] } (name)}
	<section style:--x={x} style:--y={y} style:--w={w} style:--h={h}>
		<div>
			<h2>{title}</h2>
			<p>{text}</p>
			{#if group}<p class="today"><a href={`#${group}`}>What works today</a></p>{/if}
		</div>
		<figure><Screen {name} {alt} sizes="(min-width: 60rem) max(1040px, 73vw), 160vw" /></figure>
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
