<script lang="ts" module>
	import drawing from '../../../../assets/logo/openstentor-voice.svg?raw';
	import { bump, smooth, speech } from '#lib/speech.ts';

	/* The official file is the only source of the shape: here, each bar with the half of its height. */
	const [, WIDTH = 0, HEIGHT = 0] = /viewBox="0 0 (\d+) (\d+)"/.exec(drawing)?.map(Number) ?? [];
	const BARS = [...drawing.matchAll(/M([\d.]+) ([\d.]+)V([\d.]+)" stroke="(#\w+)"/g)].map(([, x, from, to, colour]) => ({
		x: Number(x),
		half: (Number(to) - Number(from)) / 2,
		colour
	}));
	const LAST = BARS.length - 1;
	/** Distance of each bar from the middle, from 0 to 1. */
	const AWAY = BARS.map((_, i) => Math.abs((2 * i) / LAST - 1));

	/** Seconds a word takes to go from the middle to the ends. */
	const TRAVEL = 0.6;
	/** How far a hand reaches on each side, in units of the drawing. */
	const REACH = 85;

	/** One voice among others: its own pace, its own height, its own pauses. */
	function murmur(i: number, time: number): number {
		const own = (i * 0.618034) % 1;
		const pace = 3.1 + own * 3.4;
		const word = 0.5 + 0.5 * Math.sin(time * pace + own * 40);
		const breath = 0.5 + 0.5 * Math.sin(time * pace * 0.23 + i * 2.4);
		return 7 + (12 + 30 * ((i * 0.381966) % 1)) * word * breath;
	}
</script>

<script lang="ts">
	const lines: SVGLineElement[] = $state([]);
	let svg: SVGSVGElement;
	let hand = 0;
	let touched = 0;
	let lift = 0;
	let drawn: number[] = [];

	const follow = (event: PointerEvent) => {
		const box = svg.getBoundingClientRect();
		const x = ((event.clientX - box.left) / box.width) * WIDTH;
		hand = lift < 0.05 ? x : hand + (x - hand) * 0.5;
		touched = 1;
	};
	const leave = () => (touched = 0);

	interface Moment {
		/** From fifty voices, 0, to one, 1. */
		together: number;
		/** For how long that one has been speaking, in seconds, and how present it is, from 0 to 1. */
		spoken: number;
		presence: number;
		time: number;
		elapsed: number;
	}

	export function draw({ together, spoken, presence, time, elapsed }: Moment) {
		lift += (touched - lift) * (1 - Math.exp(-elapsed * 9));
		BARS.forEach(({ x, half }, i) => {
			const away = AWAY[i] ?? 0;
			const step = smooth(0.2 + away * 0.45, 0.55 + away * 0.45, together);
			const voice = half * (1 + presence * speech(spoken - away * TRAVEL));
			const own = step < 1 ? murmur(i, time) : 0;
			const near = lift > 0.01 ? lift * bump((x - hand) / REACH) * (12 + half * 0.1) : 0;
			const length = own + (voice - own) * step + near;
			if (Math.abs((drawn[i] ?? -1) - length) < 0.05) return;
			drawn[i] = length;
			lines[i]?.setAttribute('y1', (HEIGHT / 2 - length).toFixed(1));
			lines[i]?.setAttribute('y2', (HEIGHT / 2 + length).toFixed(1));
		});
	}

	/** Back to the drawing, exactly. */
	export function rest() {
		drawn = [];
		BARS.forEach(({ half }, i) => {
			lines[i]?.setAttribute('y1', (HEIGHT / 2 - half).toFixed(1));
			lines[i]?.setAttribute('y2', (HEIGHT / 2 + half).toFixed(1));
		});
	}
</script>

<svg
	bind:this={svg}
	viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
	width={WIDTH}
	height={HEIGHT}
	aria-hidden="true"
	onpointermove={follow}
	onpointerdown={follow}
	onpointerleave={leave}
	onpointercancel={leave}
	onpointerup={(event) => event.pointerType === 'mouse' || leave()}
>
	{#each BARS as { x, half, colour }, i (i)}
		<line bind:this={lines[i]} x1={x} x2={x} y1={(HEIGHT / 2 - half).toFixed(1)} y2={(HEIGHT / 2 + half).toFixed(1)} stroke={colour} />
	{/each}
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		height: auto;
		overflow: visible;
		stroke-width: 14;
		stroke-linecap: round;
		touch-action: pan-y;
	}
</style>
