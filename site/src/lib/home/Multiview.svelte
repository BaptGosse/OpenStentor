<script lang="ts">
	import { BANKS } from '#lib/desk.ts';
	import { SWITCHER } from '#lib/studio/scenes.ts';

	interface Props {
		/** The scenes of OBS, in the order of the pads, and what is said of the one that is seen. */
		names: string[];
		live: string;
		/** The scene on air, counted from 0. */
		air: number;
	}

	let { names, live, air }: Props = $props();
	const colour = (tile: number) => BANKS[0]?.[SWITCHER[tile] ?? 0]?.colour;
</script>

<!-- What a video switcher shows: every scene at once, a red frame on the one on air and a green one on the next. -->
<ul class="multiview">
	{#each names as name, tile (tile)}
		<li class={{ air: tile === air, next: tile === (air + 1) % names.length }} style:--pad={colour(tile)}>
			<svg viewBox="0 0 160 90" aria-hidden="true">
				<rect width="160" height="90" class="ground" />
				{#if tile === 0}
					<path class="far" d="M0 62h160v28H0z" />
					<circle class="near" cx="80" cy="38" r="17" />
					<path class="near" d="M44 90c0-20 15-30 36-30s36 10 36 30z" />
				{:else if tile === 1}
					<path class="far" d="M0 66 34 34l22 20 30-32 42 40 12-10 20 18v20H0z" />
					<circle class="far" cx="126" cy="20" r="8" />
					<path class="near" d="M8 56h38v26H8z" />
					<circle class="ground" cx="27" cy="66" r="5" />
					<path class="ground" d="M16 82c0-7 5-10 11-10s11 3 11 10z" />
				{:else if tile === 2}
					<path class="far" d="M14 12h104v62H14z" />
					<path class="near" d="M14 12h104v9H14zM24 32h52v5H24zM24 44h72v5H24zM24 56h40v5H24z" />
					<circle class="near" cx="134" cy="56" r="9" />
					<path class="near" d="M116 86c0-11 8-17 18-17s18 6 18 17z" />
				{:else}
					<circle class="far" cx="80" cy="45" r="30" />
					<path class="near" d="M68 31h8v28h-8zM84 31h8v28h-8z" />
				{/if}
			</svg>
			<span class="name">{name}</span>
			{#if tile === air}<span class="live">{live}</span>{/if}
		</li>
	{/each}
</ul>

<style>
	.multiview {
		--air: #e5342b;
		--next: #1f9d4d;

		display: grid;
		grid-template-columns: repeat(4, minmax(0, 10rem));
		justify-content: center;
		gap: 0.75rem;
		width: 100%;
		margin: 1.5rem 0 0;
		padding: 0;
		list-style: none;
	}

	li {
		position: relative;
		display: grid;
		gap: 0.4375rem;
		justify-items: center;
		color: var(--quiet);
		font-size: 0.9375rem;
		line-height: 1.2;
	}

	svg {
		display: block;
		width: 100%;
		outline: 3px solid transparent;
		outline-offset: 2px;
	}

	.ground {
		fill: color-mix(in oklab, var(--pad) 30%, #17171b);
	}

	.far {
		fill: color-mix(in oklab, var(--pad) 62%, #17171b);
	}

	.near {
		fill: color-mix(in oklab, var(--pad) 72%, #fff);
	}

	.next svg {
		outline-color: var(--next);
	}

	.air {
		color: var(--ink);
		font-weight: 600;

		& svg {
			outline-color: var(--air);
		}
	}

	.live {
		position: absolute;
		top: 0;
		left: 0;
		padding: 0.125rem 0.4375rem 0.1875rem;
		background: var(--air);
		color: #fff;
		font-size: 0.75rem;
		font-weight: 600;
		white-space: nowrap;
	}

	/* In the film of a wide window: beside the pads, in their order, two by two. */
	:global(.live) .multiview {
		opacity: var(--text, 1);
	}

	@media (min-width: 60rem) and (min-aspect-ratio: 13/10) and (min-height: 34.01rem) {
		:global(.live) .multiview {
			position: absolute;
			left: 60%;
			top: 53svh;
			grid-template-columns: repeat(2, minmax(0, 1fr));
			gap: 1rem 1.125rem;
			width: min(28vw, 46svh);
			margin: 0;
		}

		:global(.live) li {
			font-size: 1.0625rem;
		}
	}

	@media (max-width: 44rem), (max-height: 34rem) and (min-aspect-ratio: 5/4) {
		.multiview {
			gap: 0.5rem;
			margin-top: 1rem;
		}

		li {
			font-size: 0.8125rem;
		}

		svg {
			outline-width: 2px;
			outline-offset: 1px;
		}

		.live {
			top: auto;
			right: 0;
			bottom: 1.4375rem;
			left: 0;
			padding-inline: 0.125rem;
			font-size: 0.6875rem;
			text-align: center;
		}
	}

	@media (max-height: 34rem) and (min-aspect-ratio: 5/4) {
		.multiview {
			margin-top: 0.625rem;
		}

		li {
			gap: 0.25rem;
			font-size: 0.75rem;
		}

		.live {
			bottom: 1.125rem;
		}
	}
</style>
