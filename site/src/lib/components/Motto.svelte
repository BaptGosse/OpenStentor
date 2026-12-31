<script lang="ts">
	import type { Attachment } from 'svelte/attachments';
	import { bump, smooth } from '#lib/speech.ts';
	import Voice from './Voice.svelte';

	let { motto, story, link }: { motto: readonly [string, string]; story: string; link?: { href: string; label: string } | undefined } = $props();

	let voice: Voice;
	let title: HTMLElement;

	/** Fifty voices become one while the section comes to the middle of the window, then that one speaks. */
	const perform: Attachment<HTMLElement> = (section) => {
		const still = matchMedia('(prefers-reduced-motion: reduce)');
		const thrifty = (navigator as Navigator & { connection?: { saveData?: boolean } }).connection?.saveData;
		const bars = section.querySelector('svg');
		let visible = false;
		let frame = 0;
		let last = 0;
		let said = [-1, -1];
		let together = -1;
		let spoken = 0;
		let presence = 0;

		/** How far a part has come, from the foot of the window, 0, to its place once the section is centred, 1. */
		const come = (part: Element, shift: number) => {
			const { top, height } = part.getBoundingClientRect();
			const from = innerHeight * 0.98;
			const way = from - (top + height / 2 - shift);
			return way < 60 ? 1 : Math.min(1, Math.max(0, (from - (top + height / 2)) / way));
		};
		const tell = (name: string, value: number) => section.style.setProperty(name, value.toFixed(3));

		const play = (now: number) => {
			frame = requestAnimationFrame(play);
			const elapsed = Math.min(0.1, (now - last) / 1000);
			last = now;
			const { top, height } = section.getBoundingClientRect();
			const root = document.documentElement;
			const shift = Math.min(Math.max(0, top + height / 2 - innerHeight / 2), root.scrollHeight - innerHeight - scrollY);
			const ease = 1 - Math.exp(-elapsed * 10);
			const goal = [come(title, shift), bars ? come(bars, shift) : 1];
			const next = goal.map((to, i) => {
				const from = i ? together : (said[0] ?? -1);
				return from < 0 || Math.abs(to - from) < 0.0005 ? to : from + (to - from) * ease;
			});
			const [words = 1, unison = 1] = next;
			if (words !== said[0]) {
				tell('--first', smooth(0.2, 0.7, words));
				tell('--second', smooth(0.45, 0.9, words));
				tell('--open', bump((words - 0.8) / 0.2));
				said = [words];
			}
			together = unison;
			presence = Math.min(1, Math.max(0, presence + (unison > 0.985 ? elapsed : -elapsed * 4)));
			spoken = presence ? spoken + elapsed : 0;
			voice.draw({ together: unison, spoken, presence, time: now / 1000, elapsed });
		};
		const run = () => {
			cancelAnimationFrame(frame);
			if (still.matches || thrifty) {
				for (const name of ['--first', '--second', '--open']) section.style.removeProperty(name);
				said = [-1];
				voice.rest();
				return;
			}
			if (!visible || document.hidden) return;
			last = performance.now();
			frame = requestAnimationFrame(play);
		};

		const watcher = new IntersectionObserver(([entry]) => {
			visible = entry?.isIntersecting ?? false;
			run();
		});
		watcher.observe(section);
		document.addEventListener('visibilitychange', run);
		still.addEventListener('change', run);
		return () => {
			cancelAnimationFrame(frame);
			watcher.disconnect();
			document.removeEventListener('visibilitychange', run);
			still.removeEventListener('change', run);
		};
	};
</script>

<section aria-labelledby="motto" {@attach perform}>
	<!-- Each part keeps the room of its final weight, so that nothing moves around it. -->
	<h2 id="motto" bind:this={title}><span class="first" data-text={motto[0]}><span>{motto[0]}</span></span> <span class="second" data-text={motto[1]}><span>{motto[1]}</span></span></h2>
	<div class="voice"><Voice bind:this={voice} /></div>
	<p>{story}</p>
	{#if link}<p class="more"><a href={link.href}>{link.label}</a></p>{/if}
</section>

<style>
	section {
		padding: clamp(4rem, 9vw, 7.5rem) max(var(--gutter), (100% - var(--wide)) / 2);
		overflow-x: clip;
		background: var(--os-ink);
		color: #f5f5f7;
	}

	h2 {
		font-size: clamp(1.8rem, 5.7vw, 5.2rem);
		font-weight: 700;
		letter-spacing: -0.025em;
		line-height: 1.02;
		text-wrap: balance;
	}

	h2 > span {
		position: relative;
		display: inline-block;
		white-space: nowrap;
	}

	h2 > span::after {
		content: attr(data-text) / '';
		visibility: hidden;
	}

	h2 > span > span {
		position: absolute;
		left: 0;
		top: 0;
	}

	/* What a letter loses in weight goes between the letters: the words stay in place. */
	.first > span {
		font-weight: calc(300 + 400 * var(--first, 1));
		letter-spacing: calc(0.019em - 0.044em * var(--first, 1));
		opacity: calc(0.6 + 0.4 * var(--first, 1));
	}

	.second > span {
		font-weight: calc(300 + 400 * var(--second, 1));
		letter-spacing: calc(0.016em - 0.041em * var(--second, 1) + 0.034em * var(--open, 0));
		opacity: calc(0.6 + 0.4 * var(--second, 1));
	}

	.voice {
		margin-block: clamp(2rem, 5vw, 4rem);
	}

	p {
		max-width: 44ch;
		color: #c9c9cf;
		font-size: 1.0625rem;
	}

	.more {
		margin-top: 0.75rem;
	}

	a {
		color: #f5f5f7;
	}

	a:focus-visible {
		outline-color: #f5f5f7;
	}
</style>
