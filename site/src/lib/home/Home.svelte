<script lang="ts">
	import { tick } from 'svelte';
	import type { Attachment } from 'svelte/attachments';
	import { asset } from '$app/paths';
	import Meta from '#lib/components/Meta.svelte';
	import { DeskState } from '#lib/desk.svelte.ts';
	import { generated } from '#lib/generated.ts';
	import { typo } from '#lib/i18n.ts';
	import type { Picture } from '#lib/screenshots.ts';
	import type { ReleaseState } from '#lib/server/releases.ts';
	import { LENGTH, SCENES, SHORT, type Scene } from '#lib/studio/scenes.ts';
	import Compatible from './Compatible.svelte';
	import Controls from './Controls.svelte';
	import { COPY, type Lang } from './copy.ts';
	import Downloads from './Downloads.svelte';
	import type { Film } from './film.ts';
	import Get from './Get.svelte';
	import { Machine } from './machine.svelte.ts';
	import Mark from './Mark.svelte';
	import Screen from '#lib/components/Screen.svelte';
	import { FILM } from './screens.ts';
	import Skip from './Skip.svelte';
	import Words from './Words.svelte';

	let { lang, release, stills, views }: { lang: Lang; release: ReleaseState; stills: Record<string, { width: number; height: number }>; views: Picture[] } = $props();

	const copy = $derived(COPY[lang]);
	const desk = new DeskState();
	// svelte-ignore state_referenced_locally
	const machine = new Machine(release);
	let live = $state(false);
	/** The pictures that stand for the film have been covered by it. */
	let settled = $state(false);
	let failed = $state(false);
	let over = $state(false);
	let reel: Film | undefined;
	let curtain: HTMLElement | undefined;
	let mark: Mark | undefined = $state();
	let app: HTMLElement | undefined = $state();

	/** The width the film gives to the window of the application. */
	const WINDOW = '(max-width: 60rem) 640px, min(92vw, (100svh - 142px) * 1.6)';
	const ring = (scene: Scene, name: string) => (scene === 'opening' && name in stills ? `url(${generated(`stills/${name}.webp`)})` : undefined);
	const GESTURES: Partial<Record<Scene, 'level' | 'press'>> = { faders: 'level', mixes: 'level', pads: 'press' };

	/** Once the page is there, and has nothing more urgent to do. */
	const leisure = () =>
		new Promise<void>((done) => {
			const soon = () => ('requestIdleCallback' in window ? requestIdleCallback(() => done(), { timeout: 1200 }) : setTimeout(done, 200));
			if (document.readyState === 'complete') soon();
			else addEventListener('load', soon, { once: true });
		});

	const projector: Attachment<HTMLElement> = (journey) => {
		const wanted = matchMedia(FILM);
		const thrifty = (navigator as Navigator & { connection?: { saveData?: boolean } }).connection?.saveData;
		const canvas = journey.querySelector('canvas');
		let current = 0;

		/** The pictures take the place of the film, at the scene where it was. */
		const give = (reason: unknown) => {
			console.info('The console is shown as pictures:', reason);
			const scenes = [...journey.querySelectorAll<HTMLElement>('section')];
			const here = scrollY > 0 ? scenes.findLast((scene) => scene.getBoundingClientRect().top <= 1) : undefined;
			reel?.stop();
			reel = undefined;
			live = false;
			failed = true;
			for (const element of journey.querySelectorAll<HTMLElement>('.words, .pictured, .mark, .letter')) element.removeAttribute('style');
			mark?.turn(1, 0);
			void tick().then(() => here?.scrollIntoView({ behavior: 'instant' }));
		};
		const start = async () => {
			const turn = ++current;
			reel?.stop();
			reel = undefined;
			live = settled = false;
			if (!wanted.matches || failed) return;
			if (thrifty || !('WebGL2RenderingContext' in window)) return give(thrifty ? 'the visitor saves data' : 'no WebGL 2');
			await leisure();
			if (turn !== current) return;
			try {
				const [{ film }] = await Promise.all([
					import('./film.ts'),
					...[400, 500, 600].map((weight) => document.fonts.load(`${weight} 20px 'Radio Canada Variable'`))
				]);
				const view = journey.querySelector<HTMLElement>('.view');
				if (turn !== current || !view || !canvas) return;
				const made = await film({
					view,
					canvas,
					desk,
					window: () => app,
					scenes: [...journey.querySelectorAll<HTMLElement>('section')],
					names: copy.channels,
					mark: { element: journey.querySelector<HTMLElement>('.mark'), turn: (volume, time) => mark?.turn(volume, time) },
					onready: (same) => {
						live = true;
						if (same) settled = true;
						else setTimeout(() => (settled = live), 700);
					},
					onover: (value) => (over = value),
					onfail: give
				});
				if (turn === current && !failed) reel = made;
				else made.stop();
			} catch (error) {
				give(error);
			}
		};
		void machine.look();
		void start();
		wanted.addEventListener('change', start);
		return () => {
			current = -1;
			wanted.removeEventListener('change', start);
			reel?.stop();
		};
	};

	/** From one end of the film to the other: the picture leaves, then the last moment before the arrival plays. */
	const travel = async (event: MouseEvent, to: 'opening' | 'download') => {
		if (event.button || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
		const target = document.getElementById(to);
		if (!target) return;
		event.preventDefault();
		if (reel && curtain) {
			await curtain.animate({ opacity: [0, 1] }, { duration: 180, easing: 'ease-in', fill: 'forwards' }).finished;
			reel.jump(SCENES.indexOf(to));
			curtain.animate({ opacity: [1, 0] }, { duration: 420, delay: 60, easing: 'ease-out', fill: 'both' });
		} else target.scrollIntoView({ behavior: 'instant' });
		target.focus({ preventScroll: true });
	};
</script>

<svelte:head>
	{#if lang === 'en'}<script src={asset('language.js')}></script>{/if}
</svelte:head>

<Meta title={copy.title} description={copy.description} {lang} />

<div class={['journey', live && 'live', settled && 'settled', failed && 'pictures']} {@attach projector}>
	{#if !failed}<Skip {over} labels={copy.film} {travel} />{/if}
	<div class="view">
		<canvas aria-hidden="true"></canvas>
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
		{@const { above, title, text } = copy.scenes[scene]}
		<section id={scene} tabindex="-1" aria-labelledby={`title-${scene}`} style:--long={LENGTH[scene]} style:--short={SHORT[scene]} style:--ring-full={ring(scene, 'ring')} style:--ring-bare={ring(scene, 'ring-bare')}>
			<div class="frame">
				{#if scene === 'download'}<div class="mark"><Mark bind:this={mark} /></div>{/if}
				<Words id={`title-${scene}`} level={index ? 2 : 1} above={typo(above, lang)} title={typo(title, lang)} text={typo(text, lang)} gesture={GESTURES[scene] ?? 'light'}>
					{#if scene === 'opening' || scene === 'download'}
						<div class="act"><Get {machine} {lang} large={scene === 'download'} /></div>
						<p class="note">{scene === 'download' ? copy.plain : copy.note}</p>
					{/if}
				</Words>
				{#if scene === 'app'}
					{#if views.includes('channels')}
						<Screen class="still application" name="channels" alt={typo(copy.screen, lang)} sizes="(max-width: 44rem) 185vw, (min-width: 64rem) 60rem, 92vw" />
					{/if}
				{:else if scene in stills}
					<picture>
						{#if index}<source media="(max-width: 44rem)" srcset={generated(`stills/${scene}-narrow.webp`)} width={stills[`${scene}-narrow`]?.width} height={stills[`${scene}-narrow`]?.height} />{/if}
						<img class={index ? 'still' : 'still console'} src={generated(`stills/${scene}.webp`)} alt="" width={stills[scene]?.width} height={stills[scene]?.height} loading={index ? 'lazy' : 'eager'} />
					</picture>
				{/if}
				{#if scene === 'opening'}<p class="pictured">{typo(copy.pictured, lang)}</p>{/if}
			</div>
		</section>
	{/each}
</div>

<Downloads {machine} {lang} />
<Compatible {lang} />

<style>
	:global(html):has(.journey) {
		color-scheme: light;
	}

	.journey {
		--side: max(clamp(1.25rem, 2.5vw, 2.5rem), env(safe-area-inset-right));

		position: relative;
		isolation: isolate;
		padding-bottom: 5rem;
		overflow-x: clip;
		background: linear-gradient(to top, var(--os-paper), var(--os-mist) 80svh);
		color: var(--os-ink);
	}

	.view {
		display: none;
	}

	.curtain {
		position: fixed;
		inset: var(--bar) 0 0;
		z-index: 4;
		background: var(--os-mist);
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

	.frame :global(.application) {
		width: calc(100% - 2 * var(--gutter));
		margin-top: 2.5rem;
		border-radius: 10px;
	}

	/* On a narrow screen: the gain knob, at a size that can be read, rather than the whole window. */
	@media (max-width: 44rem) {
		.frame :global(.still:not(.application)) {
			width: 100%;
		}

		.frame :global(.application) {
			aspect-ratio: 4 / 5;
			object-fit: cover;
			object-position: 31% 50%;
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
		color: var(--os-graphite);
		font-size: 0.9375rem;
		text-wrap: balance;
	}

	.pictured {
		max-width: 46em;
		margin-inline: auto;
		padding-inline: var(--gutter);
		color: var(--os-graphite);
		font-size: 0.8125rem;
		line-height: 1.4;
		text-align: center;
		text-wrap: balance;
	}

	/*
	 * The opening: the ring around the headline, the console that waits under it. `--edge` is where it waits, `--unit`
	 * the size of one unit of its drawing. The film follows the same rules, and starts from these very pictures.
	 */
	#opening {
		--edge: 91svh;
		--note: 3.25rem;
		--radius: min(32.5vw, (var(--edge) - var(--note) - 76px) / 2.9);
		--unit: max(min(80svh / 1430, 72vw / 1630) * 1.15, var(--radius) * 3 / 1630);

		& .frame {
			position: relative;
			padding-top: 0;
		}

		& :global(.words) {
			position: relative;
			align-content: center;
			height: calc(var(--edge) - var(--note) - 76px);
			margin-top: calc(66px - var(--bar));
			background: var(--ring-full) center / calc(var(--radius) * 3.4) no-repeat;
		}

		& :global(.above) {
			max-width: 13em;
			font-size: clamp(0.8125rem, var(--radius) * 0.085, 1.75rem);
		}

		& :global(h1) {
			font-size: calc(var(--radius) * 0.27);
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
			width: min(100%, 2100 * var(--unit));
			margin-top: 1rem;
		}

		& .pictured {
			margin-top: 0.5rem;
		}
	}

	@media (min-width: 60rem) {
		#opening {
			--note: 34px;
		}
	}

	@media (min-width: 78rem) and (min-aspect-ratio: 8/5) {
		#opening {
			--note: 0px;
		}
	}

	/* The ring holds the headline alone. The sentence under it says everything: one note is enough. */
	@media (max-width: 44rem), (max-height: 34rem) and (min-aspect-ratio: 5/4) {
		#opening {
			--edge: 88svh;
			--ring: min(100vw - 1.5rem, 88svh - 15rem);
			--unit: max(104vw / 1630, (88svh - 56px) / 1410);

			& :global(.words) {
				height: auto;
				margin-top: 0;
				padding-top: 1.75rem;
				background: none;
			}

			& :global(.above) {
				max-width: none;
				font-size: clamp(0.9375rem, 4.3vw, 1.25rem);
			}

			& :global(h1) {
				position: relative;
				display: grid;
				place-content: center;
				width: var(--ring);
				height: var(--ring);
				margin: 1rem 0 0.25rem;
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

			& .act {
				margin-top: 0;
			}

			& .note {
				display: none;
			}

			& .console {
				width: 100%;
				margin-top: 1.5rem;
			}
		}
	}

	@media (prefers-reduced-motion: no-preference) and (scripting: enabled) {
		.journey:not(.pictures) {
			margin-top: calc(-1 * var(--bar));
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

			canvas {
				pointer-events: auto;
				position: absolute;
				inset: 0;
				width: 100%;
				height: 100%;
				opacity: 0;
				touch-action: manipulation;
				transition: opacity 600ms;
			}

			&.live canvas {
				opacity: 1;
			}

			/* Nothing to see when one picture takes the place of the same one. */
			&.settled canvas {
				transition: none;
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

			/* Under the console, which slides over it. */
			#opening {
				z-index: -1;
			}

			#opening .frame {
				position: sticky;
				align-content: start;
				padding-top: 66px;
				overflow: clip;
			}

			#opening :global(.words) {
				z-index: 1;
				margin-top: 0;
			}

			/* The picture of the console, cut by the foot of the window as the film cuts it. */
			#opening .console {
				position: absolute;
				left: 50%;
				top: calc(var(--edge) - 250 * var(--unit));
				display: block;
				width: calc(2100 * var(--unit));
				max-width: none;
				margin: 0 0 0 calc(-1050 * var(--unit));
			}

			&.settled #opening {
				--ring-full: none !important;
				--ring-bare: none !important;
			}

			&.settled #opening .console {
				visibility: hidden;
			}

			#opening .pictured {
				position: absolute;
				inset: auto 0 calc(100svh - var(--edge) + 10px);
				z-index: 1;
			}

			/* Wide enough for the sentence to stand beside the console, over the button. */
			@media (min-width: 78rem) and (min-aspect-ratio: 8/5) {
				#opening .pictured {
					inset: auto var(--side) 4.875rem auto;
					width: 11rem;
					padding: 0;
					text-align: start;
					text-wrap: pretty;
				}
			}

			#download .frame {
				padding-top: calc(var(--bar) + 5svh + 1rem);
			}

			#download .act,
			#download .note {
				opacity: var(--text, 1);
			}

			.act,
			.note {
				pointer-events: auto;
			}

			.frame :global(.still:not(.console)) {
				display: none;
			}

			@media (max-width: 44rem) {
				.frame {
					padding-top: calc(var(--bar) + clamp(0.75rem, 3svh, 1.75rem));
				}

				.mark {
					width: clamp(5.5rem, 13svh, 7rem);
					margin-bottom: 1rem;
				}

				#opening .frame {
					align-content: center;
					padding-block: calc(var(--bar) + 0.25rem) calc(100svh - var(--edge) + 4.25rem);
				}

				#opening :global(.words) {
					padding-top: 0;
				}
			}

			/* A finger: shorter scenes, whose words stay in place until they go. */
			@media (pointer: coarse) {
				section {
					--length: var(--short);
				}

				&.live section:not(:last-of-type) {
					height: calc((var(--length) + 1) * 100svh);
					margin-bottom: -100svh;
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

				.frame :global(.above) {
					font-size: 1rem;
				}

				.frame :global(.text) {
					margin-top: 0.5rem;
					font-size: clamp(0.9375rem, min(2.2vw, 4.4svh), 1.125rem);
					line-height: 1.38;
					text-wrap: pretty;
				}

				#opening {
					--edge: 94svh;
					--ring: min(44vw, 94svh - 6.75rem);
				}

				#opening .frame {
					grid-template-columns: minmax(0, 1fr);
					align-content: center;
					padding-block: calc(var(--bar) + 0.25rem) calc(6svh + 2.25rem);
				}

				#opening :global(.words) {
					grid-template: 1fr auto / minmax(0, 1fr) auto;
					column-gap: 1.5rem;
					padding: 0 var(--gutter);
				}

				#opening :global(.above) {
					align-self: end;
					font-size: clamp(1.125rem, 2.8vw, 1.75rem);
				}

				#opening :global(h1) {
					grid-area: 1 / 2 / 3 / 3;
					margin: 0;
				}

				#opening .act {
					align-self: start;
					margin: 0.875rem 0 calc(var(--ring) * 0.3);
				}

				#opening .pictured {
					inset: auto calc(var(--ring) + var(--gutter) + 1.5rem) calc(6svh + 0.625rem) 0;
					text-align: start;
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

				#download .note {
					max-width: none;
					margin-top: 0.375rem;
					font-size: 0.8125rem;
				}
			}
		}
	}
</style>
