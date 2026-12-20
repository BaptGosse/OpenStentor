<script lang="ts">
	import { flushSync } from 'svelte';
	import type { Attachment } from 'svelte/attachments';
	import { afterNavigate, beforeNavigate } from '$app/navigation';
	import { arrival } from '#lib/arrival.ts';
	import { updated } from '$app/state';
	import Meta from '#lib/components/Meta.svelte';
	import { DeskState } from '#lib/desk.svelte.ts';
	import { page } from '$app/state';
	import { generated } from '#lib/generated.ts';
	import { typo } from '#lib/i18n.ts';
	import { DEFAULT } from '#lib/lang/languages.ts';
	import { needed } from '#lib/lang/needed.ts';
	import { pathOf } from '#lib/lang/links.ts';
	import { homePath } from '#lib/lang/paths.ts';
	import { href } from '#lib/lang/resolve.ts';
	import { application, website } from '#lib/structured.ts';
	import { nightly } from '#lib/theme.ts';
	import { theme } from '#lib/theme.svelte.ts';
	import type { Picture } from '#lib/screenshots.ts';
	import type { ReleaseState } from '#lib/server/releases.ts';
	import { LENGTH, SCENES, SHORT, type Scene } from '#lib/studio/scenes.ts';
	import Compatible from './Compatible.svelte';
	import Controls from './Controls.svelte';
	import Downloads from './Downloads.svelte';
	import type { Step } from './film.ts';
	import { Refusal } from './fault.ts';
	import { isBeta } from '#lib/downloads.ts';
	import Get from './Get.svelte';
	import { Machine } from './machine.svelte.ts';
	import Mark from './Mark.svelte';
	import Multiview from './Multiview.svelte';
	import { projector } from './projector.ts';
	import { FILM } from './screens.ts';
	import Screen from '#lib/components/Screen.svelte';
	import Skip from './Skip.svelte';
	import Words from './Words.svelte';

	let { lang, release, stills, views }: { lang: string; release: ReleaseState; stills: Record<string, { width: number; height: number }>; views: Picture[] } = $props();

	const copy = $derived(needed(page.data.copy));
	const desk = new DeskState();
	// svelte-ignore state_referenced_locally
	const machine = new Machine(release);
	/** Two words under the first button say that it is a beta, in place of the note. The whole sentence is with the files. */
	const beta = $derived(release.status === 'released' && isBeta(release.release.version));
	/** The film has taken the place of the pictures. */
	let live = $state(false);
	let step = $state<Step>('first');
	let air = $state(0);
	let show: ReturnType<typeof projector> | undefined;
	let curtain: HTMLElement | undefined;
	let mark: Mark | undefined = $state();
	let app: HTMLElement | undefined = $state();

	/** The width the film gives to the window of the application. */
	const WINDOW = '(max-width: 60rem) 920px, min(92vw, (100svh - 142px) * 1.6)';
	/** The picture of a scene, for a light page or for a dark one. */
	const file = (name: string) => generated(`stills/${name}.webp`);
	const ring = (scene: Scene, name: string) => (scene === 'opening' && name in stills ? `var(--day, url(${file(name)})) var(--night, url(${file(`${name}-dark`)}))` : undefined);
	const NARROW = '(max-width: 44rem)';
	const GESTURES: Partial<Record<Scene, 'level' | 'press'>> = { faders: 'level', mixes: 'level', pads: 'press' };

	let code: Promise<typeof import('./film.ts')> | undefined;
	let letters: Promise<unknown> | undefined;
	/** The code of the film and the letters of the words are asked for as soon as the page is alive, and only once. */
	const prepare = () => {
		code ??= import('./film.ts').catch((cause: unknown) => {
			code = undefined;
			throw new Refusal('missing', { cause });
		});
		letters ??= Promise.allSettled([400, 500, 600].map((weight) => document.fonts.load(`${weight} 20px 'Radio Canada Variable'`)));
		return code;
	};

	const play: Attachment<HTMLElement> = (journey) => {
		void machine.look();
		if (matchMedia(FILM).matches && 'WebGL2RenderingContext' in window) prepare().catch(() => undefined);
		show = projector({
			journey,
			lay: (film) => flushSync(() => (live = film)),
			outdated: () => updated.check(),
			async build(canvas, onfail) {
				const { film } = await prepare();
				await Promise.race([letters, new Promise((done) => setTimeout(done, 2500))]);
				return film({
					view: canvas.parentElement ?? journey,
					canvas,
					desk,
					window: () => app,
					scenes: [...journey.querySelectorAll<HTMLElement>('section')],
					names: copy.channels,
					mark: { element: journey.querySelector<HTMLElement>('.mark'), turn: (volume, time) => mark?.turn(volume, time) },
					night: () => theme.dark,
					onstep: (value) => (step = value),
					onair: (value) => (air = value),
					onfail
				});
			}
		});
		return () => show?.stop();
	};

	/**
	 * The bar of the site, and the one of the browser on a phone, take the colour of the page that passes under them.
	 * Going down, the bar leaves the film alone; it comes back with the first move up.
	 */
	const blend: Attachment<HTMLElement> = (journey) => {
		const { style } = document.documentElement;
		const header = document.querySelector<HTMLElement>('body header');
		if (!header) return;
		void theme.dark;
		let shown = -1;
		let frame = 0;
		let last = scrollY;
		const paint = () => {
			frame = 0;
			if (scrollY < 8 || Math.abs(scrollY - last) > 6) {
				header.toggleAttribute('data-away', scrollY >= 8 && scrollY > last);
				last = scrollY;
			}
			const left = (journey.getBoundingClientRect().bottom - header.offsetHeight) / (innerHeight * 0.8);
			const stage = Math.round(Math.min(1, Math.max(0, left)) * 100);
			if (stage === shown) return;
			shown = stage;
			style.setProperty('--under-bar', `color-mix(in srgb, var(--stage) ${stage}%, var(--ground))`);
			const { backgroundColor } = getComputedStyle(header);
			for (const bar of document.querySelectorAll('meta[name=theme-color]')) bar.setAttribute('content', backgroundColor);
		};
		const later = () => (frame ||= requestAnimationFrame(paint));
		paint();
		addEventListener('scroll', later, { passive: true });
		addEventListener('resize', later);
		return () => {
			cancelAnimationFrame(frame);
			removeEventListener('scroll', later);
			removeEventListener('resize', later);
			style.removeProperty('--under-bar');
			header.removeAttribute('data-away');
		};
	};

	/* The film draws its next picture in the light of the page. */
	$effect(() => {
		void theme.dark;
		show?.film()?.wake();
	});

	/* The page is not as tall with its pictures as with the film: the place is kept as a moment, not as a height. */
	beforeNavigate(() => show?.keep());
	afterNavigate(({ type }) => {
		const entry = arrival();
		if (type === 'popstate' || (type === 'enter' && (entry === 'reload' || entry === 'back_forward'))) show?.land();
	});

	/** From one end of the film to the other: the picture leaves, then the last moment before the arrival plays. */
	const travel = async (event: MouseEvent, to: 'opening' | 'download') => {
		if (event.button || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
		const target = document.getElementById(to);
		if (!target) return;
		event.preventDefault();
		const film = show?.film();
		if (film && curtain) {
			await curtain.animate({ opacity: [0, 1] }, { duration: 180, easing: 'ease-in', fill: 'forwards' }).finished;
			film.jump(SCENES.indexOf(to));
			curtain.animate({ opacity: [1, 0] }, { duration: 420, delay: 60, easing: 'ease-out', fill: 'both' });
		} else target.scrollIntoView({ behavior: 'instant' });
		target.focus({ preventScroll: true });
	};
</script>

<Meta
	title={copy.title}
	description={copy.description}
	{lang}
	data={[application(lang, copy.description, homePath(lang), release.status === 'released' ? { version: release.release.version, url: release.release.url } : undefined), ...(lang === DEFAULT ? [website()] : [])]}
/>

<div class={['journey', live && 'live']} {@attach play} {@attach blend}>
	{#if live}<Skip {step} labels={copy.film} {travel} />{/if}
	<div class="view">
		{#if live && views.includes('channels')}
			<figure class="window" aria-hidden="true" bind:this={app}>
				<Screen name="channels" alt="" sizes={WINDOW} />
				{#if views.includes('channels-advanced')}<Screen class="advanced" name="channels-advanced" alt="" sizes={WINDOW} />{/if}
			</figure>
		{/if}
		{#if live}<Controls {desk} label={copy.console} />{/if}
	</div>
	<div class="curtain" bind:this={curtain}></div>

	{#each SCENES as scene, index (scene)}
		{@const { title, text } = copy.scenes[scene]}
		<section id={scene} tabindex="-1" aria-labelledby={`title-${scene}`} style:--long={LENGTH[scene]} style:--short={SHORT[scene]} style:--ring-full={ring(scene, 'ring')} style:--ring-bare={ring(scene, 'ring-bare')}>
			<div class="frame">
				{#if scene === 'download'}<div class="mark"><Mark bind:this={mark} /></div>{/if}
				<Words id={`title-${scene}`} level={index ? 2 : 1} title={typo(title, lang)} text={typo(text, lang)} gesture={GESTURES[scene] ?? 'light'}>
					{#if scene === 'opening' || scene === 'download'}
						<div class="act"><Get {machine} {lang} large={scene === 'download'} /></div>
						{#if scene === 'download' || !beta}<p class="note">{scene === 'download' ? copy.plain : copy.note}</p>{/if}
					{/if}
					{#if scene === 'everywhere'}
						<dl class="places">
							{#each copy.everywhere.places as [place, means] (place)}
								<div><dt>{typo(place, lang)}</dt><dd>{typo(means, lang)}</dd></div>
							{/each}
						</dl>
						<p class="with"><a href={href(pathOf('guides', lang, page.data.offered))}>{copy.everywhere.guides}</a> <span class="notice">{typo(copy.everywhere.notice, lang)}</span></p>
					{:else if scene === 'obs'}
						<Multiview names={copy.obs.scenes} live={copy.obs.live} {air} />
					{/if}
				</Words>
				{#if scene === 'opening'}
					<p class="pictured">{typo(copy.pictured, lang)}</p>
					<p class="met">{typo(copy.plain, lang).replaceAll('-', '-\u2060')}</p>
				{/if}
				{#if scene === 'app'}
					{#if views.includes('channels')}
						<Screen class="still application" name="channels" alt={typo(copy.screen, lang)} sizes="(max-width: 44rem) 110vw, (min-width: 64rem) 60rem, 92vw" />
					{/if}
				{:else if scene in stills}
					<picture>
						<!-- The script of the head rewrites the condition of each dark picture when a theme has been chosen, then this one does. -->
						{#if index}<source data-night={NARROW} media={nightly(theme.choice, NARROW)} srcset={file(`${scene}-narrow-dark`)} width={stills[`${scene}-narrow-dark`]?.width} height={stills[`${scene}-narrow-dark`]?.height} />{/if}
						<source data-night="" media={nightly(theme.choice)} srcset={file(`${scene}-dark`)} width={stills[`${scene}-dark`]?.width} height={stills[`${scene}-dark`]?.height} />
						{#if index}<source media={NARROW} srcset={file(`${scene}-narrow`)} width={stills[`${scene}-narrow`]?.width} height={stills[`${scene}-narrow`]?.height} />{/if}
						<!-- All of them wait until their place is known. The script of the head asks for the first one at once. -->
						<img class={index ? 'still' : 'still console'} src={file(scene)} alt="" width={stills[scene]?.width} height={stills[scene]?.height} loading="lazy" />
					</picture>
				{/if}
			</div>
		</section>
	{/each}
</div>

<Downloads {machine} {lang} />
<Compatible {lang} />

<style>
	/*
	 * The page is its pictures: each scene shows its words, then the console. The film takes their place when it can be
	 * drawn (`live`), and gives it back. Nothing here waits for it.
	 */
	.journey {
		--side: max(clamp(1.25rem, 2.5vw, 2.5rem), env(safe-area-inset-right));

		position: relative;
		isolation: isolate;
		margin-top: calc(-1 * var(--bar));
		padding-bottom: 5rem;
		overflow-x: clip;
		background: linear-gradient(to top, var(--ground), var(--stage) 80svh);
		color: var(--ink);
		/* Centred words are cut only where a very long one would not fit. */
		hyphenate-limit-chars: 14 5 5;
	}

	.view {
		display: none;
	}

	.curtain {
		position: fixed;
		inset: var(--bar) 0 0;
		z-index: 4;
		background: var(--stage);
		opacity: 0;
		pointer-events: none;
	}

	section:focus {
		outline: none;
	}

	picture {
		display: contents;
	}

	.frame {
		padding-top: clamp(5.5rem, 13vw, 10rem);
	}

	/* A picture ends by itself, or at the edges of the window. */
	.frame :global(.still) {
		width: min(100%, 64rem);
		margin: 1.5rem auto 0;
	}

	/* Where the picture does not reach the edges of the window, the ground around the console fades. */
	@media (min-width: 60rem) {
		.frame :global(.still:not(.console, .application)) {
			mask-image: linear-gradient(90deg, transparent, #000 7%, #000 93%, transparent);
		}
	}

	.frame :global(.application) {
		width: calc(100% - 2 * var(--gutter));
		margin-top: 2.5rem;
		border-radius: 10px;
	}

	/* On a narrow screen: the page of the channel, without the menu beside it. */
	@media (max-width: 44rem) {
		.frame :global(.still:not(.application)) {
			width: 100%;
		}

		.frame :global(.application) {
			aspect-ratio: 1096 / 800;
			object-fit: cover;
			object-position: 100% 50%;
		}
	}

	.mark {
		width: clamp(6.5rem, 15svh, 8.5rem);
		aspect-ratio: 1;
		margin: 0 auto 1.75rem;
	}

	.act {
		margin-top: 1.5rem;
	}

	.note {
		max-width: 34em;
		margin-top: 0.875rem;
		color: var(--quiet);
		font-size: 0.9375rem;
		text-wrap: balance;
	}

	/* Where the sound goes, and by what: large enough to be read from the film. */
	.places {
		display: grid;
		gap: 0.5rem;
		margin: 1.375rem 0 0;
		font-size: clamp(1rem, 0.9rem + 0.35vw, 1.25rem);
		line-height: 1.3;
		text-align: start;
		opacity: var(--text, 1);

		& div {
			display: grid;
			grid-template-columns: minmax(0, 1fr) minmax(0, 1.45fr);
			gap: 1.25rem;
		}

		& dt {
			text-align: end;
			font-weight: 600;
		}

		& dd {
			margin: 0;
			color: var(--quiet);
		}

		/* Side by side where there is room: the console keeps its place under them. */
		@media (min-width: 60rem) and (min-aspect-ratio: 1/1) {
			grid-template-columns: repeat(4, minmax(0, 14.5rem));
			gap: 2rem;
			text-align: center;

			& div {
				display: block;
			}

			& dt {
				margin-bottom: 0.1875rem;
				text-align: center;
			}

			& dd {
				text-wrap: balance;
			}
		}
	}

	/* The way to the guides, and the notice of a mark named above: small, under the words. */
	.with {
		max-width: 40em;
		margin-top: 1.125rem;
		color: var(--quiet);
		font-size: 0.9375rem;
		line-height: 1.45;
		opacity: var(--text, 1);
		text-wrap: balance;
	}

	.with a {
		white-space: nowrap;
	}

	.notice {
		display: inline-block;
		margin-inline-start: 0.5rem;
		color: var(--quiet);
		font-size: 0.75rem;
		opacity: var(--text, 1);
	}

	.pictured {
		max-width: 46em;
		margin-inline: auto;
		padding-inline: var(--gutter);
		color: var(--quiet);
		font-size: 0.8125rem;
		line-height: 1.4;
		text-align: center;
		text-wrap: balance;
	}

	.met {
		display: none;
	}

	/*
	 * The opening: the ring around the headline, the console that waits under it. `--edge` is where it waits, `--unit`
	 * the size of one unit of its drawing. The film follows the same rules, and starts from these very pictures.
	 */
	#opening {
		--edge: 91svh;
		--note: 3.25rem;
		--radius: min(32.5vw, (var(--edge) - var(--note) - 76px) / 2.9);
		--unit: min(max(min(80svh / 1430, 72vw / 1630) * 1.15, var(--radius) * 3 / 1630), 92vw / 1630);

		& .frame {
			position: relative;
			height: calc(var(--edge) + 1600 * var(--unit));
			padding-top: 66px;
			overflow: clip;
		}

		& :global(.words) {
			position: relative;
			z-index: 1;
			align-content: center;
			height: calc(var(--edge) - var(--note) - 76px);
			background: var(--ring-full) center / calc(var(--radius) * 3.4) no-repeat;
		}

		& :global(h1) {
			font-size: calc(var(--radius) * 0.24);
		}

		& :global(.text) {
			max-width: 15em;
			margin-top: calc(var(--radius) * 0.05);
			color: inherit;
			font-size: clamp(0.8125rem, var(--radius) * 0.075, 1.5rem);
			font-weight: 600;
		}

		& .act {
			margin-top: calc(var(--radius) * 0.085);
		}

		& .note {
			max-width: 15em;
			margin-top: calc(var(--radius) * 0.045);
			font-size: clamp(0.8125rem, var(--radius) * 0.056, 1rem);
			line-height: 1.35;
		}

		& .console {
			position: absolute;
			left: 50%;
			top: calc(var(--edge) - 250 * var(--unit));
			width: calc(2100 * var(--unit));
			max-width: none;
			margin: 0 0 0 calc(-1050 * var(--unit));
		}

		& .pictured {
			position: absolute;
			inset: 0 0 auto;
			z-index: 1;
			display: grid;
			align-content: end;
			height: calc(var(--edge) - 10px);
		}
	}

	@media (min-width: 60rem) {
		#opening {
			--note: 34px;
		}
	}

	/* Wide enough for the caption of the console to stand beside it, over the button. */
	@media (min-width: 78rem) and (min-aspect-ratio: 8/5) {
		#opening {
			--note: 0px;

			& .pictured {
				inset: 0 var(--side) auto auto;
				height: calc(100svh - 4.875rem);
				padding: 0;
				text-align: end;
			}
		}
	}

	/* The ring holds the headline alone, the other words are around it, and the console comes right after them, whole. */
	@media (max-width: 44rem), (max-height: 34rem) and (min-aspect-ratio: 5/4) {
		#opening {
			--ring: max(min(100vw - 1.75rem, 82svh - 15.5rem), min(11rem, 100vw - 1.75rem));
			--unit: calc(92vw / 1630);

			& .frame {
				height: auto;
				padding-top: calc(var(--bar) + clamp(0.75rem, 2.5svh, 1.5rem));
			}

			& :global(.words) {
				height: auto;
				background: none;
			}

			& :global(h1) {
				position: relative;
				display: grid;
				place-content: center;
				width: var(--ring);
				height: var(--ring);
				margin: 0;
				font-size: calc(var(--ring) * 0.12);
			}

			/* The picture holds 3.4 radii, the headline 2.72. */
			& :global(h1)::before {
				content: '';
				position: absolute;
				z-index: -1;
				inset: calc(var(--ring) * -0.125);
				background: var(--ring-bare) center / contain no-repeat;
			}

			/* Clear of the longest bars of the ring. */
			& :global(.text) {
				max-width: none;
				margin-top: calc(var(--ring) * 0.04 + 0.625rem);
				font-size: clamp(0.9375rem, 4.3vw, 1.25rem);
			}

			& .act {
				margin-top: 0.875rem;
			}

			& .note {
				display: none;
			}

			& .pictured {
				position: relative;
				display: block;
				width: 100%;
				height: auto;
				margin-top: 0.875rem;
			}

			& .console {
				position: relative;
				top: auto;
				margin-top: calc(0.875rem - 250 * var(--unit));
			}
		}
	}

	/* A phone held sideways: the words on the left, the ring on the right, the console under both. */
	@media (max-height: 34rem) and (min-aspect-ratio: 5/4) {
		#opening {
			--ring: min(44vw, 94svh - 6.75rem);
			--unit: calc(min(70vw, 84svh * 1.15) / 1630);

			& :global(.words) {
				grid-template: 1fr auto / minmax(0, 1fr) auto;
				justify-items: start;
				column-gap: 1.5rem;
				text-align: start;
			}

			& :global(.text) {
				align-self: end;
				margin: 0;
				font-size: clamp(1.125rem, 2.8vw, 1.75rem);
			}

			& :global(h1) {
				grid-area: 1 / 2 / 3 / 3;
				margin: 0;
			}

			& .act {
				align-self: start;
				margin: 0.875rem 0 calc(var(--ring) * 0.3);
			}

			& .pictured {
				position: absolute;
				width: auto;
				inset: calc(var(--bar) + clamp(0.75rem, 2.5svh, 1.5rem) + var(--ring) - 3.75rem) calc(var(--ring) + var(--gutter) + 1.5rem) auto 0;
				margin: 0;
				text-align: start;
			}
		}
	}

	/* The film. Its picture stays in place behind the words, and the scroll drives it. */
	.journey.live {
		padding-bottom: 0;
		overflow-x: visible;

		/* As tall as the window once the bars of the browser are folded: nothing is drawn again when they move. */
		.view {
			position: sticky;
			top: 0;
			display: block;
			height: 100lvh;
			overflow: hidden;
			pointer-events: none;
		}

		.view :global(canvas) {
			position: absolute;
			inset: 0;
			width: 100%;
			height: 100%;
			pointer-events: auto;
			touch-action: manipulation;
		}

		.window {
			position: absolute;
			left: 0;
			top: 0;
			width: 1280px;
			height: 800px;
			transform-origin: 0 0;
			visibility: hidden;
			border-radius: 12px;
			overflow: hidden;
			background: #2a2a2a;
			outline: var(--day, none) var(--night, #5a5a64 solid 1px);
			pointer-events: none;
			will-change: transform;
		}

		.window :global(img) {
			position: absolute;
			inset: 0;
			width: 100%;
			height: 100%;
		}

		.window :global(.advanced) {
			opacity: var(--advanced, 0);
		}

		section {
			--length: var(--long);

			position: relative;
			height: calc(var(--length) * 100svh);
			pointer-events: none;
		}

		section:first-of-type {
			margin-top: -100lvh;
		}

		section:last-of-type {
			height: calc((var(--length) - 1) * 100svh + 100lvh);
		}

		.frame {
			position: sticky;
			top: 0;
			display: grid;
			align-content: start;
			height: 100svh;
			min-height: 0;
			padding-top: calc(var(--bar) + 5.5svh);
		}

		.frame :global(.still:not(.console)) {
			display: none;
		}

		/* Under the console, which slides over it. */
		#opening {
			z-index: -1;
		}

		#opening .frame {
			position: sticky;
			height: 100svh;
			padding-top: 66px;
		}

		#opening {
			--ring-full: none !important;
			--ring-bare: none !important;
		}

		#opening .console {
			visibility: hidden;
		}

		#download .frame {
			padding-top: calc(var(--bar) + 5svh + 1rem);
		}

		#download .act,
		#download .note {
			opacity: var(--text, 1);
		}

		.act,
		.note,
		.with a {
			pointer-events: auto;
		}

		@media (max-width: 44rem) {
			.frame {
				padding-top: calc(var(--bar) + clamp(0.75rem, 3svh, 1.75rem));
			}

			.mark {
				width: clamp(5.5rem, 13svh, 7rem);
				margin-bottom: 1rem;
			}

			/* Already said over the whole console. */
			#download .note {
				display: none;
			}
		}

		@media (max-width: 44rem), (max-height: 34rem) and (min-aspect-ratio: 5/4) {
			#opening .frame {
				padding-top: calc(var(--bar) + clamp(0.75rem, 2.5svh, 1.5rem));
			}
		}

		/* A finger: shorter scenes. One gesture leads from one to the next. */
		@media (pointer: coarse) {
			section {
				--length: var(--short);
			}
		}

		/* There, and in a narrow window, the words stay in place until they go. */
		@media (pointer: coarse), (max-width: 44rem), (max-aspect-ratio: 1/1) {
			section:not(:last-of-type) {
				height: calc((var(--length) + 1) * 100svh);
				margin-bottom: -100svh;
			}
		}

		/* What the software is, said over the whole console, between the opening and the first scene. */
		@media (max-width: 44rem), (max-aspect-ratio: 1/1), (max-height: 34rem) and (min-aspect-ratio: 5/4) {
			.met {
				position: absolute;
				inset: calc(var(--bar) + clamp(1rem, 3.5svh, 2.5rem)) 0 auto;
				z-index: 1;
				display: block;
				max-width: 25em;
				margin-inline: auto;
				padding-inline: var(--gutter);
				font-size: clamp(1.1875rem, min(5.2vw, 3svh), 1.875rem);
				font-weight: 600;
				line-height: 1.3;
				letter-spacing: -0.01em;
				text-align: center;
				text-wrap: balance;
				visibility: hidden;
			}
		}

		/* On a phone the list says it all: the console keeps the room of the sentence. */
		@media (max-width: 44rem), (max-height: 34rem) and (min-aspect-ratio: 5/4) {
			#everywhere :global(.text) {
				display: none;
			}

			.places {
				gap: 0.375rem;
				margin-top: 0.875rem;
				font-size: clamp(0.875rem, 4.1vw, 1rem);
			}

			.with {
				margin-top: 0.75rem;
			}
		}

		/* On the smallest ones the scene of OBS, which has just been seen, is enough for the last line. */
		@media (max-width: 44rem) and (max-height: 41rem) {
			.places div:last-child {
				display: none;
			}
		}

		/* A phone held sideways: the words on the left, the picture on the right. */
		@media (max-height: 34rem) and (min-aspect-ratio: 5/4) {
			.frame {
				grid-template-columns: minmax(0, 46vw);
				align-content: center;
				padding-block: calc(var(--bar) + 0.25rem) 0.5rem;
			}

			.frame :global(.words) {
				justify-items: start;
				padding-inline-end: 0;
				text-align: start;
			}

			.frame :global(h2) {
				font-size: clamp(1.625rem, min(4.2vw, 9.5svh), 3rem);
			}

			.frame :global(.text) {
				margin-top: 0.5rem;
				font-size: clamp(0.9375rem, min(2.2vw, 4.4svh), 1.125rem);
				line-height: 1.38;
				text-wrap: pretty;
			}

			/* The scene of OBS has just been seen. */
			.places div:last-child {
				display: none;
			}

			.places {
				gap: 0.25rem;
				margin-top: 0.625rem;
				font-size: 0.875rem;

				& div {
					grid-template-columns: minmax(0, 1fr) minmax(0, 1.6fr);
					gap: 0.75rem;
				}

				& dt {
					text-align: start;
				}
			}

			.with {
				margin-top: 0.5rem;
				font-size: 0.8125rem;
			}

			.met {
				inset: var(--bar) auto 0 0;
				align-content: center;
				width: 42vw;
				margin: 0;
				padding-inline-end: 0;
				font-size: clamp(1.1875rem, 2.8vw, 1.75rem);
				text-align: start;
			}

			#opening .frame {
				display: block;
			}

			#opening :global(.words) {
				padding-inline-end: var(--gutter);
			}

			#download .frame {
				grid-template-columns: minmax(0, 1fr);
				align-content: start;
				padding-block: calc(var(--bar) + 0.25rem) 0;
			}

			#download .mark {
				width: min(5.5rem, 20svh);
				margin-bottom: 0.125rem;
			}

			#download :global(.words) {
				justify-items: center;
				text-align: center;
				padding-inline-end: var(--gutter);
			}

			#download .act {
				margin-top: 0.5rem;
			}

			#download :global(.action.large) {
				padding: 0.5rem 1.5rem;
				font-size: 1.0625rem;
			}

			/* Already said over the whole console. */
			#download .note {
				display: none;
			}
		}
	}

	/* The words slide to their place; the page stays out of the transition, because Chrome gives every click to the root element while it takes part. */
	:global(:root) {
		view-transition-name: none;
	}

	:global(::view-transition) {
		pointer-events: none;
	}

	:global(::view-transition-group(words)) {
		animation-duration: 500ms;
		animation-timing-function: var(--os-easing-arrive);
	}
</style>
