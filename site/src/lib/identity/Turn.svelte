<script lang="ts">
	import { PIECES, pose } from './turn.ts';

	const first = pose(0);
	const paths: SVGPathElement[] = $state([]);
	let cap: SVGCircleElement | undefined = $state();
	let pointer: SVGLineElement | undefined = $state();
	let drawn = 0;

	/** Shows a moment of the turn: whole numbers are the drawings themselves. */
	export function draw(moment: number) {
		if (moment === drawn) return;
		drawn = moment;
		const now = pose(moment);
		now.pieces.forEach(({ d, fill }, i) => {
			paths[i]?.setAttribute('d', d);
			paths[i]?.setAttribute('fill', fill);
		});
		if (cap) {
			cap.setAttribute('r', now.cap.radius.toFixed(2));
			cap.setAttribute('fill', now.cap.fill);
			cap.setAttribute('stroke-width', now.cap.width.toFixed(2));
			cap.style.setProperty('--edge', now.cap.edge);
		}
		if (pointer) {
			pointer.setAttribute('x1', now.pointer.from.toFixed(2));
			pointer.setAttribute('x2', now.pointer.to.toFixed(2));
			pointer.setAttribute('stroke-width', now.pointer.width.toFixed(2));
			pointer.setAttribute('transform', `translate(256 256) rotate(${now.pointer.angle.toFixed(2)})`);
		}
	}

	/** The knob, to take hold of. */
	export const knob = () => cap;
</script>

<svg viewBox="0 0 512 512" aria-hidden="true">
	{#each first.pieces as { d, fill }, i (i)}
		<path bind:this={paths[i]} {d} {fill} style:--i={i / PIECES} />
	{/each}
	<circle bind:this={cap} cx="256" cy="256" r={first.cap.radius} fill={first.cap.fill} stroke-width={first.cap.width} style:--edge={first.cap.edge} />
	<g><line bind:this={pointer} x1={first.pointer.from.toFixed(2)} x2={first.pointer.to.toFixed(2)} stroke="#fff" stroke-width={first.pointer.width} transform={`translate(256 256) rotate(${first.pointer.angle})`} /></g>
</svg>

<style>
	svg {
		display: block;
		overflow: visible;
		stroke-linecap: round;
	}

	circle {
		stroke: light-dark(var(--edge), #4b4b54);
	}

	line {
		pointer-events: none;
	}

	path,
	g {
		transform-origin: 256px 256px;
	}

	/* As the page opens, the mark does what its animated file does: the knob turns and each bar comes out from under it. */
	@media (prefers-reduced-motion: no-preference) {
		path {
			animation: out 0.6s var(--arrive) calc(0.1s + 0.5s * var(--i)) backwards;
		}

		g {
			animation: turn 1.1s var(--arrive) backwards;
		}
	}

	@keyframes out {
		from {
			scale: 0.42;
		}
	}

	@keyframes turn {
		from {
			rotate: -270deg;
		}
	}
</style>
