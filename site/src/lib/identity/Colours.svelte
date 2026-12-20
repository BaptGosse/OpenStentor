<script lang="ts">
	import type { BrandCopy } from '#lib/lang/types.ts';
	import { typo } from '#lib/i18n.ts';
	import { fill } from '#lib/lang/plural.ts';
	import { CALM, ROLES, SOUND, valueOf, type ColourId } from './colours.ts';

	let { text, lang }: { text: BrandCopy['colours']; lang: string } = $props();

	let taken = $state<ColourId | null>(null);
	let timer: ReturnType<typeof setTimeout> | undefined;
	const said = $derived(taken ? fill(text.copied, { value: valueOf(taken) }) : '');

	async function take(id: ColourId) {
		await navigator.clipboard.writeText(valueOf(id));
		taken = id;
		clearTimeout(timer);
		timer = setTimeout(() => (taken = null), 2400);
	}
</script>

{#snippet colour(id: ColourId)}
	<li class={id} style:--colour={valueOf(id)}>
		<button type="button" onclick={() => take(id)}>
			<span class="face"><svg viewBox="0 0 24 24" width="28" height="28" aria-hidden="true" class:shown={taken === id}><path d="M5 12.5 10 17.5 19.5 7" /></svg></span>
			<span class="words">
				<b>{text.names[id]}</b>
				<span class="value">{valueOf(id)}</span>
				<span class="role">{typo(text.roles[ROLES[id]], lang)}</span>
			</span>
		</button>
	</li>
{/snippet}

<section aria-labelledby="colours">
	<h2 id="colours">{typo(text.title, lang)}</h2>
	<div class="intro">
		<p class="lead">{typo(text.lead, lang)}</p>
		<p>{typo(text.text, lang)}</p>
	</div>
	<ul class="calm">
		{#each CALM as id (id)}{@render colour(id)}{/each}
	</ul>
	<ul class="sound">
		{#each SOUND as id (id)}{@render colour(id)}{/each}
	</ul>
	<p class="hint">{said || typo(text.press, lang)}</p>
	<p class="visually-hidden" role="status">{said}</p>
</section>

<style>
	section {
		padding: clamp(4.5rem, 10vw, 8rem) max(var(--gutter), (100% - var(--wide)) / 2);
	}

	h2 {
		font-size: clamp(2.25rem, 1.4rem + 3.4vw, 4.5rem);
		line-height: 1.02;
		letter-spacing: var(--os-font-tracking-headline);
	}

	.intro {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 1.25rem clamp(2rem, 5vw, 5rem);
		margin-top: 1.75rem;
	}

	.intro p {
		margin: 0;
	}

	.intro p + p {
		color: var(--ink-2);
	}

	.lead {
		color: var(--ink);
	}

	ul {
		display: grid;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	button {
		display: flex;
		flex-direction: column;
		width: 100%;
		height: 100%;
		padding: 0;
		border: 0;
		background: none;
		text-align: start;
	}

	.face {
		display: grid;
		place-items: center;
		background: var(--colour);
	}

	svg {
		fill: none;
		stroke: #fff;
		stroke-width: 3;
		stroke-linecap: round;
		stroke-linejoin: round;
		stroke-dasharray: 22;
		stroke-dashoffset: 22;
		opacity: 0;
	}

	svg.shown {
		stroke-dashoffset: 0;
		opacity: 1;
	}

	:is(.paper, .mist, .teal, .green, .sun) svg {
		stroke: var(--os-ink);
	}

	.words {
		display: block;
		font-size: 0.9375rem;
		line-height: 1.4;
	}

	.words > * {
		display: block;
	}

	b {
		font-size: 1.0625rem;
	}

	.value {
		font-variant-numeric: tabular-nums;
	}

	.role {
		margin-top: 0.25rem;
		color: var(--ink-2);
		hyphens: auto;
	}

	/* The calm ones are grounds: they touch, and the widest is the one a page uses most. */
	.calm {
		grid-template-columns: 4fr 3fr 2fr 1.6fr;
		margin-top: 3.5rem;
	}

	.calm .face {
		height: clamp(9rem, 17vw, 14rem);
		border-block: 1px solid var(--line);
	}

	.calm li:first-child .face {
		border-inline-start: 1px solid var(--line);
	}

	.calm li:last-child .face {
		border-inline-end: 1px solid var(--line);
	}

	.calm .words {
		padding: 0.875rem 1rem 0 0;
	}

	.calm button:hover .value,
	.sound button:hover .value {
		text-decoration: underline;
		text-underline-offset: 0.2em;
	}

	/* The colours of sound are pads: they are made to be pressed. */
	.sound {
		grid-template-columns: repeat(7, 1fr);
		gap: clamp(0.75rem, 1.6vw, 1.25rem);
		margin-top: 3rem;
	}

	.sound .face {
		aspect-ratio: 1;
		margin-bottom: 0.875rem;
		border-radius: var(--os-shape-pad-radius);
	}

	.hint {
		margin-top: 2rem;
		color: var(--ink-2);
	}

	@media (prefers-reduced-motion: no-preference) {
		.face {
			transition: scale var(--os-duration-key) var(--arrive);
		}

		.sound button:active .face {
			scale: 0.94;
		}

		svg.shown {
			transition: stroke-dashoffset 0.25s var(--arrive);
		}
	}

	@media (max-width: 58rem) {
		.intro {
			grid-template-columns: minmax(0, 1fr);
		}

		/* One line for each: the pad, then its name, its value and its use. */
		.sound {
			grid-template-columns: repeat(2, minmax(0, 1fr));
			gap: 1rem 2rem;
		}

		.sound button {
			display: grid;
			grid-template-columns: 4.5rem minmax(0, 1fr);
			gap: 1rem;
			align-items: center;
		}

		.sound .face {
			margin: 0;
		}
	}

	@media (max-width: 40rem) {
		.calm {
			grid-template-columns: 1fr 1fr;
			row-gap: 1.5rem;
		}

		.calm .face {
			height: 7rem;
		}

		.calm li:nth-child(odd) .face {
			border-inline-start: 1px solid var(--line);
		}

		.calm li:nth-child(even) .face {
			border-inline-end: 1px solid var(--line);
		}

		.sound {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
