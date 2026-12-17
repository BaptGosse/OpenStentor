<script lang="ts">
	import type { Step } from './film.ts';

	interface Props {
		/** Before the film, in a narrow window, the button would hide the console: it waits. Once the film is over, it goes back to the start. */
		step: Step;
		labels: { skip: string; again: string };
		travel: (event: MouseEvent, to: 'opening' | 'download') => void;
	}

	let { step, labels, travel }: Props = $props();

	const over = $derived(step === 'over');
	const to = $derived(over ? 'opening' : 'download');
</script>

<div class="skip">
	<a href={`#${to}`} class={[step]} onclick={(event) => travel(event, to)}>
		{over ? labels.again : labels.skip}
		<svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true"><path d="M8 2.5v11M3.5 9 8 13.5 12.500 9" /></svg>
	</a>
</div>

<style>
	/* As tall as the film, so that the button leaves with it. It stays at the foot of the window, over the bar of the phone. */
	.skip {
		--foot: calc(3.25rem + env(safe-area-inset-bottom));

		position: absolute;
		inset: 0;
		z-index: 5;
		display: grid;
		align-items: start;
		justify-items: end;
		padding: 0 var(--side) 0.875rem;
		pointer-events: none;
	}

	a {
		position: sticky;
		top: calc(100svh - var(--foot));
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.4375rem 0.875rem 0.4375rem 1rem;
		border-radius: 99px;
		background: light-dark(var(--os-paper), #3a3a42);
		color: var(--ink);
		font-size: 0.9375rem;
		font-weight: 600;
		text-decoration: none;
		white-space: nowrap;
		pointer-events: auto;
		transition: background-color var(--os-duration-key), opacity var(--os-duration-panel);
	}

	.first:not(:focus-visible) {
		opacity: 0;
		pointer-events: none;
	}

	@media (hover: hover) {
		a:hover {
			background: light-dark(#e6e6ea, #4a4a54);
		}
	}

	svg {
		fill: none;
		stroke: currentColor;
		stroke-width: 2;
		stroke-linecap: round;
		stroke-linejoin: round;
	}

	.over svg {
		rotate: 180deg;
	}

	@media (min-width: 78rem) and (min-aspect-ratio: 8/5) {
		.skip {
			--foot: 4rem;
		}
	}
</style>
