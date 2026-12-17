<script lang="ts" module>
	import { smooth } from '#lib/speech.ts';
	import { follow } from './turn.ts';

	/** The part of the way between two stops where the drawing holds still, at each end. */
	const HOLD = 0.16;
	const turned = (way: number) => smooth(HOLD, 1 - HOLD, way);

	/** The way that gives a turn: the other way round, for the hand on the knob. */
	function wayOf(turn: number): number {
		let [low, high] = [HOLD, 1 - HOLD];
		for (let i = 0; i < 24; i++) {
			const middle = (low + high) / 2;
			if (turned(middle) < turn) low = middle;
			else high = middle;
		}
		return (low + high) / 2;
	}

	/** How wide a line of the headline is, in ems, near enough to choose its size. */
	const widthOf = (line: string) => [...line].reduce((sum, sign) => sum + (/[\p{Script=Han}，。]/u.test(sign) ? 1 : /\p{Script=Cyrillic}/u.test(sign) ? 0.58 : 0.51), 0);
</script>

<script lang="ts">
	import type { Attachment } from 'svelte/attachments';
	import type { BrandCopy } from '#lib/lang/types.ts';
	import { formatSize } from '#lib/format.ts';
	import { generated } from '#lib/generated.ts';
	import { typo } from '#lib/i18n.ts';
	import { ARCHIVE, FOLDER } from './kit.ts';
	import { LINE } from './sketches.ts';
	import Turn from './Turn.svelte';

	let { text, lang, weight }: { text: BrandCopy; lang: string; weight: number } = $props();

	/** For each part: the drawing shown where nothing moves, then the drawings it came from, shown beside its words. */
	const STEPS = [
		{ id: 'knob', still: LINE.openKnob, from: [], plus: false },
		{ id: 'colours', still: LINE.inColours, from: [LINE.openKnob, LINE.eightPads], plus: true },
		{ id: 'sound', still: LINE.sound, from: [LINE.inColours, LINE.ringOfSound], plus: true },
		{ id: 'bars', still: LINE.mark, from: [LINE.fifteen, LINE.mark, LINE.eleven], plus: false },
		{ id: 'voice', still: LINE.voice, from: [], plus: false }
	] as const;

	const lines = $derived(text.heading.split('\n').map((line) => typo(line, lang)));

	let turn: Turn;

	/** The place in the page turns the knob, and the hand on the knob moves the page: one is always the other. */
	const perform: Attachment<HTMLElement> = (story) => {
		const still = matchMedia('(prefers-reduced-motion: reduce)');
		const stage = story.querySelector<HTMLElement>('.stage');
		const parts = [...story.querySelectorAll<HTMLElement>('li > div')];
		const knob = turn.knob();
		if (!stage || !knob) return;
		let stops: number[] = [];
		let shown = -1;
		let frame = 0;
		let last = 0;
		let held: { angle: number; moment: number } | null = null;

		/** The scroll position of each stop: there, the words are in the middle of the room the drawing leaves them. */
		const measure = () => {
			const bar = parseFloat(getComputedStyle(stage).top) || 0;
			const height = stage.offsetHeight;
			const beside = height > (innerHeight - bar) * 0.75;
			const middle = beside ? bar + height / 2 : (bar + height + innerHeight) / 2;
			stops = [0, ...parts.map((part) => part.getBoundingClientRect().top + scrollY + part.offsetHeight / 2 - middle)];
		};
		const momentAt = (place: number) => {
			const step = Math.max(0, stops.findLastIndex((stop) => stop <= place));
			const [from = 0, to] = [stops[step], stops[step + 1]];
			return to === undefined ? step : step + turned((place - from) / (to - from));
		};
		const placeOf = (moment: number) => {
			const step = Math.min(stops.length - 2, Math.max(0, Math.floor(moment)));
			const [from = 0, to = 0] = [stops[step], stops[step + 1]];
			return from + wayOf(moment - step) * (to - from);
		};
		const show = (moment: number) => {
			shown = moment;
			turn.draw(moment);
			story.style.setProperty('--open', (1 - smooth(0.1, 0.75, moment)).toFixed(4));
		};
		const play = (now: number) => {
			const elapsed = Math.min(0.1, (now - last) / 1000);
			last = now;
			const goal = momentAt(scrollY);
			const next = held || shown < 0 ? goal : shown + (goal - shown) * (1 - Math.exp(-elapsed * 11));
			const there = Math.abs(goal - next) < 0.0004;
			show(there ? goal : next);
			frame = there ? 0 : requestAnimationFrame(play);
		};
		const run = () => {
			if (still.matches) {
				cancelAnimationFrame(frame);
				frame = 0;
				show(0);
				shown = -1;
			} else if (!frame) {
				last = performance.now();
				frame = requestAnimationFrame(play);
			}
		};
		const resize = () => {
			measure();
			run();
		};

		const angleOf = (event: PointerEvent) => {
			const box = knob.getBoundingClientRect();
			return (Math.atan2(event.clientY - box.top - box.height / 2, event.clientX - box.left - box.width / 2) * 180) / Math.PI;
		};
		const take = (event: PointerEvent) => {
			if (event.pointerType === 'touch' || event.button !== 0 || still.matches) return;
			event.preventDefault();
			knob.setPointerCapture(event.pointerId);
			held = { angle: angleOf(event), moment: shown };
		};
		const drag = (event: PointerEvent) => {
			if (!held) return;
			const angle = angleOf(event);
			held = { angle, moment: follow(held.moment, ((angle - held.angle + 540) % 360) - 180) };
			scrollTo({ top: placeOf(held.moment), behavior: 'instant' });
		};
		const release = () => {
			if (!held) return;
			const { moment } = held;
			held = null;
			scrollTo({ top: stops[Math.round(moment)] ?? 0, behavior: 'smooth' });
		};

		measure();
		run();
		const watcher = new ResizeObserver(resize);
		watcher.observe(story);
		addEventListener('resize', resize);
		addEventListener('scroll', run, { passive: true });
		still.addEventListener('change', run);
		knob.addEventListener('pointerdown', take);
		knob.addEventListener('pointermove', drag);
		knob.addEventListener('pointerup', release);
		knob.addEventListener('pointercancel', release);
		return () => {
			cancelAnimationFrame(frame);
			watcher.disconnect();
			removeEventListener('resize', resize);
			removeEventListener('scroll', run);
			still.removeEventListener('change', run);
			knob.removeEventListener('pointerdown', take);
			knob.removeEventListener('pointermove', drag);
			knob.removeEventListener('pointerup', release);
			knob.removeEventListener('pointercancel', release);
		};
	};
</script>

<div class="story" {@attach perform}>
	<div class="stage"><Turn bind:this={turn} /></div>
	<div class="words">
		<div class="opening" style:--line={Math.max(...lines.map(widthOf))}>
			<h1>{#each lines as line (line)}<span>{line}</span>{' '}{/each}</h1>
			<p class="lead">{typo(text.lead, lang)}</p>
			<p class="ways">
				<a class="action large" href={generated(`${FOLDER}/${ARCHIVE}`)} download>{text.kit}</a>
				<a href="#files">{text.choose}</a>
			</p>
			<p class="weight">ZIP, {formatSize(weight, lang)}</p>
		</div>
		<ol id="story">
			{#each STEPS as { id, still, from, plus } (id)}
				<li class={id}>
					<div>
						<h2>{typo(text.steps[id].title, lang)}</h2>
						<p>{typo(text.steps[id].text, lang)}</p>
						{#if from.length}
							<p class="from" class:plus aria-hidden="true">
								{#each from as drawing (drawing)}<img src={drawing} alt="" width="96" height="96" />{/each}
							</p>
						{/if}
					</div>
					<img class="still" src={still} alt="" width="512" height={id === 'voice' ? 109 : 512} />
				</li>
			{/each}
		</ol>
	</div>
</div>

<style>
	.story {
		--open: 1;
		--size: min(38vw, 62svh, 40rem);
		--middle: calc(50vw + min(19vw, 18rem));
		--aside: max(min(14vw, 15rem), (100vw - var(--wide)) * 0.36);
		/* What the opening leaves to its words: from the edge of the text to the longest bar of the mark. */
		--room: calc(var(--middle) + var(--aside) - 0.905 * var(--size) - max(var(--gutter), (100vw - var(--wide)) / 2) - 1.5rem);
		display: grid;
		position: relative;
	}

	.story > * {
		grid-area: 1 / 1;
	}

	.stage {
		position: absolute;
		inset: 0 0 auto;
		height: calc(100svh - var(--bar));
		overflow: clip;
		pointer-events: none;
	}

	/* A wide window has the drawing beside the words. It opens on the mark alone, huge and cut by the corner of the window. */
	.stage > :global(svg) {
		position: absolute;
		left: calc(var(--middle) - var(--size) / 2);
		top: calc(50% - var(--size) / 2);
		width: var(--size);
		height: var(--size);
		transform: translate(calc(var(--open) * var(--aside)), calc(var(--open) * -19svh)) scale(calc(1 + var(--open) * 0.9));
	}

	.words {
		position: relative;
		width: min(100%, var(--wide) + 2 * var(--gutter));
		min-width: 0;
		margin-inline: auto;
		padding-inline: var(--gutter);
		pointer-events: none;
	}

	.words :is(h1, h2, p) {
		pointer-events: auto;
	}

	.opening {
		display: flex;
		flex-direction: column;
		justify-content: flex-end;
		align-items: flex-start;
		min-height: calc(100svh - var(--bar));
		padding-block: 3rem clamp(3rem, 9svh, 6rem);
	}

	h1 {
		font-size: clamp(2rem, var(--room) / var(--line), 6.75rem);
	}

	h1 span {
		display: block;
	}

	.opening .lead {
		hyphens: manual;
		max-width: min(24em, max(var(--room), 18rem));
	}

	.ways {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 1rem 1.75rem;
		margin-top: 2rem;
		font-size: 1.125rem;
	}

	.weight {
		margin-top: 0.75rem;
		color: var(--ink-2);
		font-size: 0.9375rem;
	}

	ol {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li {
		display: grid;
		grid-template-columns: minmax(0, min(24rem, 41vw)) minmax(0, 1fr);
		gap: 4rem;
		align-items: center;
		padding-block: 3rem;
	}

	h2 {
		font-size: clamp(2rem, 1.4rem + 2.2vw, 3.25rem);
		line-height: 1.05;
	}

	li p {
		margin-top: 1.125rem;
		color: var(--ink-2);
		font-size: 1.1875rem;
	}

	.from {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		margin-top: 1.75rem;
	}

	.from img {
		width: 5.5rem;
		height: 5.5rem;
		padding: 0.625rem;
		background: #fff;
		outline: 1px solid light-dark(var(--line), transparent);
	}

	.plus img + img {
		margin-inline-start: 1.75rem;
	}

	.plus {
		position: relative;
	}

	.plus::after {
		content: '+' / '';
		position: absolute;
		left: 6.125rem;
		color: var(--ink);
		font-size: 1.5rem;
		font-weight: 600;
	}

	.still {
		justify-self: center;
		width: min(100%, 24rem);
		height: auto;
	}

	.voice .still {
		width: 100%;
	}

	/* The knob turns with the page only where things may move and where the scripts can do it. */
	@media (prefers-reduced-motion: no-preference) and (scripting: enabled) {
		.stage {
			position: sticky;
			inset: auto;
			top: var(--bar);
			align-self: start;
		}

		.stage :global(circle) {
			pointer-events: auto;
			cursor: grab;
		}

		.stage :global(circle:active) {
			cursor: grabbing;
		}

		li {
			min-height: 92svh;
		}

		li:last-child {
			min-height: calc(100svh - var(--bar));
		}

		.still {
			display: none;
		}
	}

	/* A narrow window has it above them: they pass under it. */
	@media (max-width: 64rem) and (max-aspect-ratio: 1) {
		.story {
			--size: min(72vw, 35svh);
			--middle: 50vw;
			--room: calc(100vw - 2 * var(--gutter));
			display: block;
		}

		.stage {
			height: 43svh;
			background: var(--ground);
			z-index: 1;
		}

		.stage > :global(svg) {
			transform: translate(calc(var(--open) * 13vw), calc(var(--open) * -4svh)) scale(calc(1 + var(--open) * 0.45));
		}

		h1 {
			font-size: clamp(2rem, var(--room) / var(--line), 4.5rem);
		}

		.opening {
			min-height: 0;
			padding-block: calc(43svh + 1.5rem) 4rem;
		}

		li {
			grid-template-columns: minmax(0, 1fr);
			gap: 2rem;
		}

		li p {
			font-size: 1.125rem;
		}
	}

	@media (max-width: 64rem) and (max-aspect-ratio: 1) and (prefers-reduced-motion: no-preference) and (scripting: enabled) {
		.opening {
			padding-block-start: 1.5rem;
		}

		li,
		li:last-child {
			min-height: calc(57svh - var(--bar));
		}

		li + li {
			margin-top: 14svh;
		}
	}
</style>
