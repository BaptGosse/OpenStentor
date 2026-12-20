import { COLOURS } from './colours.ts';
import { KNOBS } from './model.ts';
import { come, fill, GUEST_SIDE, narrowKeys, PADS_SIDE, REACH, rim, spread, WHOLE, type Key, type Layout, type Point, type Size } from './narrow.ts';
import { CUTS, onAir, SCENES, SWITCHER, type Scene } from './scenes.ts';
import { squareKeys } from './square.ts';
import { STILL, type Shot } from './shot.ts';
import type { Act } from './stage.ts';

/** How far down the window the console waits, at the opening. */
export const EDGE = 0.91;

/** The moments of the last scene, from 0 to 1 of the time it stays in place: the volume goes up, then everything is there, then it leaves. */
export const END = { knob: [0, 0.09], turn: [0.1, 0.38], mark: [0.39, 0.48], title: [0.45, 0.53], rest: [0.51, 0.57], keys: [0.58, 0.7], held: 0.9 } as const;

/** The scene at a position, the last one being the only one that reaches its own end. */
export const sceneAt = (position: number) => Math.min(Math.floor(position), SCENES.length - 1);

/** The ring of the opening: whole, between the bar and the console. The style sheet of the page follows the same rule. */
export function openingRing({ w, h }: Size) {
	const note = w >= 1248 && w / h >= 1.6 ? 0 : w >= 960 ? 34 : 52;
	const room = h * EDGE - note - 76;
	return { left: w / 2, top: 66 + room / 2, radius: Math.min(w * 0.325, room / (2 * REACH)) };
}

/** Where each scene leads the camera. `at` goes from 0, when the scene reaches the top, to 1, when the next one does. */
function keys({ w, h }: Size, { ring, rooms, edge = EDGE, unit }: Layout): Record<Scene, Key[]> {
	const s = Math.min(Math.max(w / 1440, (h / 900) * 0.8), h / 900);
	const middle = w / 2;
	const whole = Math.min((h * 0.8) / 1430, (w * 0.72) / 1630);
	const { left, top, radius } = ring ?? openingRing({ w, h });
	const near = unit ?? Math.max(whole * 1.15, (radius * 3) / 1630);
	/* Out of the window, with its shadow. Then, at the end, under the last words. */
	const gone = { x: 901, y: 20, left: middle, top: h * 1.4 };
	const last = { zoom: Math.min((w * 0.76) / 1630, (h * 0.68) / 900), elevation: 29, azimuth: 0, lens: 20, sweep: 0 };
	const dark = { display: 0, keys: 1, pads: 1, rings: 0, encoder: 0, record: 0, switches: 0 };
	const bright = { display: 1, rings: 1, encoder: 1, record: 1, switches: 1 };
	const knob = { ringX: KNOBS[2]?.x ?? 0, ringY: 223, ringLift: 1.5, ringTilt: 0, ringTurn: 0 };
	/* The whole console and the whole ring around it, under the words: the larger the ring, the further the camera. */
	const sent = rooms.everywhere ?? { left: 0, top: h * 0.4, width: w, height: h * 0.6 };
	const box = { left: sent.left + w * 0.04, top: sent.top + 8, width: sent.width - w * 0.08, height: Math.max(80, sent.height - 16) };
	const out = (azimuth: number, elevation: number, around: number) => fill({ x: 901, y: 728, lift: 0, elevation, azimuth, lens: 20 }, [...WHOLE, ...rim(around)], box, { w, h }, [0.5, 0.5]);
	/** A side of the console under the words of its scene: its foot may go out of the window, its rear never goes behind them. */
	const side = (scene: Scene, points: Point[], x: number, [from, across]: [number, number], deep: number) => {
		const room = rooms[scene] ?? { left: 0, top: h * 0.4, width: w, height: h * 0.6 };
		const air = h * 0.03;
		return (azimuth: number, elevation: number) => fill({ x, y: 800, lift: 8, elevation, azimuth, lens: 24 }, points, { left: w * from, top: room.top + air, width: w * across, height: Math.max(80, (room.height - air) * deep) }, { w, h }, [0.5, 0]);
	};
	/* The pads at the left, the pictures of OBS at their right. */
	const bank = side('obs', PADS_SIDE, 1445, [0.1, 0.46], 1.02);
	const strip = side('guests', GUEST_SIDE, 461, [0.12, 0.76], 1.3);
	return {
		opening: [
			[0, { ...STILL, ringLeft: left, ringTop: top, ringRadius: radius, ringLines: Math.min(1, Math.max(0, (radius - 130) / 60)), ringAlpha: 1, x: 901, y: 20, zoom: near, left: middle, top: h * edge }],
			[0.2, { y: 374, top: h * 0.68 }],
			[0.36, { y: 728, zoom: whole * 1.04, top: h * 0.53, ringTop: top + h * 0.1, ringRadius: whole * 290 }],
			[0.48, { zoom: whole, elevation: 85, ringAlpha: 0 }],
			[0.8, { x: 700, y: 820, zoom: whole * 1.06, top: h * 0.62, elevation: 50, azimuth: -14, ringLaid: 1 }]
		],
		voice: [
			[0, { x: 420, y: 760, lift: 0, zoom: 0.92 * s, left: middle + 40 * s, top: h * 0.835, elevation: 27, azimuth: -12, lens: 14, ringAlpha: 0, sound: 0 }],
			[0.24, { sound: 1 }],
			[0.62, { azimuth: -4, sweep: 20 }],
			[0.8, { x: 280, y: 960, lift: 40, zoom: 1.9 * s, azimuth: 30, elevation: 16, sound: 0 }]
		],
		faders: [
			[0, { x: 297, y: 1070, lift: 22, zoom: 5.8 * s, top: h * 0.84, left: middle - 80 * s, elevation: 17, azimuth: 64, lens: 27, sweep: -30, sound: 0 }],
			[0.28, { y: 900, azimuth: 54, elevation: 22, zoom: 5.4 * s, top: h * 0.82 }],
			[0.62, { y: 800, zoom: 5 * s, left: middle - 60 * s, azimuth: 49, elevation: 24, sweep: 20 }],
			[0.82, { x: 900, y: 560, lift: 20, zoom: 2 * s, left: middle, azimuth: 8, elevation: 22, sweep: 10 }]
		],
		mixes: [
			[0, { x: 1400, y: 250, lift: 16, zoom: 2.4 * s, top: h * 0.84, elevation: 26, azimuth: -20, lens: 24, ...knob, ringLaid: 1, ringGather: 0, ringLines: 0, ringAround: 68, ringAlpha: 0, sweep: 0 }],
			[0.2, { zoom: 2.6 * s, azimuth: -14, elevation: 29, ringAlpha: 1 }],
			[0.62, { zoom: 2.5 * s, azimuth: 9, elevation: 33 }],
			[0.8, { x: 1430, y: 640, zoom: 1.8 * s, azimuth: 24, elevation: 19, ringAlpha: 0 }]
		],
		pads: [
			[0, { x: 1445, y: 960, lift: 8, zoom: 2.25 * s, top: h * 0.875, elevation: 14, azimuth: 34, lens: 33, studio: 0.9, pads: 0.8, sweep: 40 }],
			[0.22, { azimuth: 28, elevation: 15, studio: 0.6, pads: 0.72 }],
			[0.62, { zoom: 2.35 * s, azimuth: 8, elevation: 18, studio: 0.6, pads: 0.72 }],
			[0.84, { ...bank(-16, 30), studio: 0.7, pads: 0.9 }]
		],
		obs: [
			[0, { ...bank(-14, 32), studio: 0.5, pads: 1, sweep: 20 }],
			[0.4, { ...bank(-2, 34) }],
			[0.76, { ...bank(8, 33), sweep: -20 }],
			[0.95, { ...out(16, 34, 760), studio: 1, sweep: 0 }]
		],
		everywhere: [
			[0, { ...out(12, 32, 760), ...spread(760), ringAlpha: 0 }],
			[0.2, { ringAlpha: 1 }],
			[0.7, { ...out(-6, 28, 1050), ...spread(1050) }],
			[0.86, { ringAlpha: 0 }]
		],
		guests: [
			[0, { ...strip(-22, 30), ...come, ringAlpha: 0, sweep: -20 }],
			[0.16, { ringAlpha: 1 }],
			[0.66, { ...strip(-6, 33), sweep: 20 }],
			[0.82, { x: 420, y: 560, zoom: 2.2 * s, azimuth: -20, elevation: 22, ringAlpha: 0 }]
		],
		record: [
			[0, { x: 250, y: 410, lift: 8, zoom: 2.9 * s, top: h * 0.86, left: middle - 60 * s, elevation: 14, azimuth: -34, lens: 27, studio: 1, sweep: -20 }],
			[0.6, { zoom: 3 * s, azimuth: -20, elevation: 16, sweep: 20 }],
			[0.8, { x: 560, y: 330, zoom: 1.8 * s, left: middle, top: h * 0.7, elevation: 40, azimuth: -6, lens: 22 }]
		],
		app: [
			[0, { x: 705, y: 317, lift: 61, zoom: 1.3 * s, top: h * 0.76, elevation: 54, azimuth: -4, lens: 17, sweep: 0 }],
			[0.3, { elevation: 66, azimuth: 0 }],
			[0.78, { elevation: 74 }],
			[0.9, { x: 901, y: 728, zoom: whole * 0.85, top: h * 0.72 }]
		],
		setup: [
			[0, { x: 901, y: 728, lift: 0, zoom: whole * 0.95, top: h * 0.77, elevation: 40, azimuth: -16, lens: 20 }],
			[0.3, { azimuth: -8, display: 0, keys: 0, pads: 0, rings: 0, encoder: 0, record: 0, switches: 0, studio: 0.85 }],
			[0.42, { azimuth: -4 }],
			[0.66, { azimuth: 8, elevation: 44, display: 1, keys: 1, pads: 1, rings: 1, encoder: 1, record: 1, switches: 1, studio: 1 }],
			[0.84, { x: 900, y: 760, zoom: whole * 1.9, azimuth: 24, elevation: 24 }]
		],
		apps: [
			[0, { x: 790, y: 800, lift: 14, zoom: 1.6 * s, top: h * 0.955, elevation: 20, azimuth: 26, lens: 24, sweep: 24, names: 0 }],
			[0.18, { names: 1 }],
			[0.6, { x: 800, zoom: 1.7 * s, azimuth: 10, elevation: 21, sweep: -20 }],
			[0.72, { names: 0 }],
			[0.97, { ...gone, lift: 0, elevation: 30, azimuth: 0, zoom: last.zoom * 1.3, sweep: 0 }]
		],
		download: [
			[0, { ...gone, ...last, ...dark }],
			[0.49, {}],
			[0.62, { top: Math.max(h * 0.69, (rooms.download?.top ?? 0) + h * 0.09) }],
			[0.63, {}],
			[0.7, bright],
			[END.held, {}],
			[0.99, gone]
		]
	};
}

const LOGARITHMIC = new Set<keyof Shot>(['zoom', 'ringRadius', 'ringAround']);

/** How far a window is from a wide one, from 0 to 1. An upright one has a film of its own. */
export const narrowness = ({ w, h }: Size, { upright }: Layout) => (upright ? 1 : 1 - smooth(1, 1.3, w / h));

/** A path through every key that never overshoots, and stays smooth from one key to the next. */
class Path {
	readonly #at: number[] = [];
	readonly #tracks = new Map<keyof Shot, { values: number[]; slopes: number[] }>();

	constructor(scenes: Record<Scene, Key[]>) {
		const full: Shot[] = [];
		let carried: Shot = STILL;
		SCENES.forEach((name, index) => {
			for (const [at, shot] of scenes[name]) {
				carried = { ...carried, ...shot };
				this.#at.push(index + at);
				full.push(carried);
			}
		});
		for (const name of Object.keys(STILL) as (keyof Shot)[]) {
			const values = full.map((shot) => (LOGARITHMIC.has(name) ? Math.log(shot[name]) : shot[name]));
			this.#tracks.set(name, { values, slopes: slopes(this.#at, values) });
		}
	}

	/** Lengths stay in logarithms, so that two paths can be mixed. */
	at(position: number): Shot {
		const at = this.#at;
		const last = at.length - 1;
		const p = Math.min(Math.max(position, at[0] ?? 0), at[last] ?? 0);
		let i = 0;
		while (i < last - 1 && p > (at[i + 1] ?? 0)) i++;
		const from = at[i] ?? 0;
		const span = (at[i + 1] ?? 1) - from;
		const t = (p - from) / span;
		const shot = { ...STILL };
		for (const [name, { values, slopes }] of this.#tracks) {
			const [a = 0, b = 0, m = 0, n = 0] = [values[i], values[i + 1], slopes[i], slopes[i + 1]];
			shot[name] = (1 + 2 * t) * (1 - t) ** 2 * a + t * (1 - t) ** 2 * span * m + t * t * (3 - 2 * t) * b + t * t * (t - 1) * span * n;
		}
		return shot;
	}
}

/** The camera along the film: composed for a wide window, for a narrow one, and in between for what is in between. */
export class Journey {
	readonly #narrow: number;
	readonly #paths: Path[];

	constructor(size: Size, layout: Layout = { rooms: {} }) {
		this.#narrow = narrowness(size, layout);
		this.#paths = [this.#narrow < 1 && keys(size, layout), this.#narrow > 0 && (layout.upright ? narrowKeys : squareKeys)(size, layout)].filter((scenes) => !!scenes).map((scenes) => new Path(scenes));
	}

	at(position: number): Shot {
		const [shot = STILL, other] = this.#paths.map((path) => path.at(position));
		const mixed = { ...shot };
		for (const name of Object.keys(STILL) as (keyof Shot)[]) {
			const value = other ? shot[name] + (other[name] - shot[name]) * this.#narrow : shot[name];
			mixed[name] = LOGARITHMIC.has(name) ? Math.exp(value) : value;
		}
		return mixed;
	}
}

function slopes(at: number[], values: number[]): number[] {
	const steps = at.slice(1).map((x, i) => ((values[i + 1] ?? 0) - (values[i] ?? 0)) / (x - (at[i] ?? 0)));
	return values.map((_, i) => {
		const [before, after] = [steps[i - 1], steps[i]];
		if (before === undefined || after === undefined || before * after <= 0) return 0;
		return (2 * before * after) / (before + after);
	});
}

export const smooth = (from: number, to: number, x: number) => {
	const t = Math.min(1, Math.max(0, (x - from) / (to - from)));
	return t * t * (3 - 2 * t);
};

/** Rises, holds and falls back. */
const gesture = (x: number, start: number, end: number) => smooth(start, start + (end - start) * 0.35, x) * (1 - smooth(start + (end - start) * 0.6, end, x));

const RESTING = [67, 79, 62, 37, 59, 70];
const ORDER = [0, 4, 1, 5, 2, 6, 3, 7];

/** Moves the parts of the console to where the scroll wants them. `rest` is where the visitor left the faders. */
export function play(act: Act, position: number, rest: number[] = RESTING) {
	const scene = sceneAt(position);
	const p = position - scene;
	const name = SCENES[scene];
	/* Every channel falls asleep but the one the sound comes to. */
	const alone = smooth(0.66, 0.95, position) * (1 - smooth(1.66, 1.9, position));
	act.faders = rest.map((value, i) => {
		if (name === 'opening' && i === 0) return value * (1 - alone);
		if (name === 'voice' && i === 0) return value * (1 - alone * (1 - smooth(0.2, 0.46, p))) + (30 - value) * smooth(0.6, 0.95, p);
		if (name === 'faders' && i === 0) return 30 + 54 * smooth(0.02, 0.46, p) + (value - 84) * smooth(0.6, 0.9, p);
		if (name === 'setup') return value * (1 - smooth(0.1 + i * 0.015, 0.28 + i * 0.015, p) * (1 - smooth(0.42 + i * 0.02, 0.6 + i * 0.02, p)));
		if (name === 'apps' && i === 4) return value - 36 * gesture(p, 0.12, 0.85);
		if (name === 'guests' && i === 1) return value * smooth(0.12, 0.5, p) + (value - value * smooth(0.12, 0.5, p)) * (1 - smooth(0, 0.08, p));
		return value;
	});
	/* At the end, the keys then the pads light up one after the other, in the colours of the bars. */
	const end = SCENES.length - 1;
	const called = (i: number) => (position < end ? (position < end - 0.02 ? 1 : 0) : smooth(0, 1, (p - END.keys[0] - i * ((END.keys[1] - END.keys[0]) / 16)) / 0.03));
	/* A guest comes in: the other channels leave it the stage. */
	const guest = name === 'guests' ? smooth(0.02, 0.2, p) * (1 - smooth(0.7, 0.9, p)) : 0;
	act.awake = rest.map((_, i) => (1 - alone * (i ? 1 : 1 - smooth(1.2, 1.3, position))) * (i === 1 ? 1 : 1 - 0.75 * guest) * called(i));
	/* The pads as a video switcher: the one of the scene on air is lit, the others are dim. */
	const switching = name === 'obs' ? smooth(0.02, 0.16, p) * (1 - smooth(0.8, 0.94, p)) : 0;
	const air = SWITCHER[onAir(position)];
	act.lit = ORDER.map((_, i) => called(6 + ORDER.indexOf(i)) * (i === air ? 1 + 0.15 * switching : 1 - 0.84 * switching));
	act.colours = position > end - 0.1 ? [...COLOURS.slice(0, 6), ...ORDER.map((_, i) => COLOURS[6 + ORDER.indexOf(i)] ?? COLOURS[12] ?? '')] : [];
	act.press = ORDER.map((_, i) => {
		const start = 0.07 + ORDER.indexOf(i) * 0.058;
		if (name === 'obs') return Math.max(0, ...CUTS.map((at, cut) => (SWITCHER[cut + 1] === i ? gesture(p, at - 0.03, at + 0.06) : 0)));
		return name === 'pads' ? gesture(p, start, start + 0.15) : 0;
	});
	const turn = name === 'mixes' ? smooth(0.04, 0.5, p) * (1 - smooth(0.75, 0.98, p)) : 0;
	act.knobs = KNOBS.map((knob, i) => knob.angle + turn * ([196, -70, 150, -190][i] ?? 0));
}

/** How far the gesture of a scene has gone: its headline arrives with it. */
export const GESTURES: Partial<Record<Scene, [from: number, to: number]>> = { faders: [0.02, 0.4], mixes: [0.02, 0.4], pads: [0.05, 0.42], voice: [0, 0.22] };

/** Level of each bar of the ring. `force` is how loud the scene is, `live` the sound being played. */
export function levels(into: Float32Array, time: number, force: number, live: number) {
	for (let i = 0; i < into.length; i++) {
		const slow = 0.5 + 0.5 * Math.sin(time * 0.9 + i * 1.7);
		const quick = 0.5 + 0.5 * Math.sin(time * 2.3 + i * 2.9 + Math.sin(time * 0.6) * 2);
		into[i] = Math.min(1.1, (0.18 + 0.5 * slow * quick + 0.22 * slow) * force + live * (0.4 + 0.6 * quick));
	}
}
