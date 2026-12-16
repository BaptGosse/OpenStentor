<script lang="ts" module>
	import drawing from '../../../../assets/logo/openstentor-mark.svg?raw';
	import { smooth } from '#lib/speech.ts';

	/* The official file is the only source of the shapes. */
	const strokes = [...drawing.matchAll(/M([\d.]+) ([\d.]+)L([\d.]+) ([\d.]+)" stroke="(#\w+)" stroke-width="(\d+)"/g)].map(([, x1, y1, x2, y2, colour, width]) => ({
		from: { x: Number(x1), y: Number(y1) },
		to: { x: Number(x2), y: Number(y2) },
		colour,
		width
	}));
	const BARS = strokes.slice(0, -1);
	const POINTER = strokes.at(-1);
	const CAP = /<circle cx="(\d+)" cy="(\d+)" r="(\d+)" fill="(#\w+)" stroke="(#\w+)" stroke-width="(\d+)"/.exec(drawing)?.slice(1) ?? [];
	const [X = 256, Y = 256] = CAP.map(Number);

	/** Degrees, clockwise from the place where the pointer rests: the mark leaves an opening around it. */
	const angle = (at: { x: number; y: number }) => (Math.atan2(at.y - Y, at.x - X) * 180) / Math.PI;
	const REST = POINTER ? angle(POINTER.to) : -45;
	const PLACES = BARS.map((bar) => (angle(bar.to) - REST + 360) % 360);
	/** Where the volume is at its lowest: at the edge of the opening, before the first bar. */
	const LOWEST = (PLACES[0] ?? 31) * 0.55;
	const PASSED = PLACES.map((place) => (place - LOWEST) / (360 - LOWEST));
	const ALONE = 0.0001;
</script>

<script lang="ts">
	const bars: SVGLineElement[] = $state([]);
	let pointer: SVGGElement | undefined = $state();

	/** Turns the knob: 0 is silence, 1 is the official mark. Each bar comes when the pointer passes it, then grows with the volume. */
	export function turn(volume: number, time: number) {
		if (pointer) pointer.style.rotate = volume < 1 ? `${(LOWEST - 360) * (1 - volume)}deg` : '';
		const unrest = Math.min(1, (1 - volume) * 8);
		BARS.forEach(({ from, to }, i) => {
			const bar = bars[i];
			if (!bar) return;
			const here = smooth(-0.004, 0.05, volume - (PASSED[i] ?? 0));
			const tremor = unrest * (0.055 * Math.sin(time * (7 + (i % 4)) + i * 2.1) + 0.035 * Math.sin(time * 13 + i * 4.7));
			const length = volume < 1 ? here * Math.max(0.02, 0.22 + 0.78 * volume ** 1.5 + tremor) : 1;
			bar.style.visibility = here > 0 ? '' : 'hidden';
			bar.style.strokeWidth = here < 1 ? String(Number(BARS[i]?.width) * Math.sqrt(here)) : '';
			bar.setAttribute('x2', (from.x + (to.x - from.x) * length + ALONE).toFixed(2));
			bar.setAttribute('y2', (from.y + (to.y - from.y) * length).toFixed(2));
		});
	}
</script>

<svg viewBox="0 0 512 512" aria-hidden="true">
	{#each BARS as { from, to, colour, width }, i (i)}
		<line bind:this={bars[i]} x1={from.x} y1={from.y} x2={to.x} y2={to.y} stroke={colour} stroke-width={width} />
	{/each}
	<circle cx={CAP[0]} cy={CAP[1]} r={CAP[2]} fill={CAP[3]} stroke={CAP[4]} stroke-width={CAP[5]} />
	{#if POINTER}
		<g bind:this={pointer}><line x1={POINTER.from.x} y1={POINTER.from.y} x2={POINTER.to.x} y2={POINTER.to.y} stroke={POINTER.colour} stroke-width={POINTER.width} /></g>
	{/if}
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		height: 100%;
		overflow: visible;
		stroke-linecap: round;
	}

	g {
		transform-origin: 256px 256px;
	}
</style>
