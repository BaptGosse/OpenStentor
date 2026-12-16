import { KNOBS } from './model.ts';
import type { Scene } from './scenes.ts';
import { STILL, type Shot } from './shot.ts';

export interface Size {
	w: number;
	h: number;
}

/** The part of the window that the words of a scene leave free, in CSS pixels. */
export interface Room {
	left: number;
	top: number;
	width: number;
	height: number;
}

/** What the page says of itself: the ring around the headline, the room of each scene, how far down the console waits. */
export interface Layout {
	ring?: { left: number; top: number; radius: number };
	/** How far down the window the console waits, at the opening, from 0 to 1. */
	edge?: number;
	/** Size of one unit of the console there: the one of the picture that the film takes over from. */
	unit?: number;
	rooms: Partial<Record<Scene, Room>>;
	/** The words stand beside the picture: a phone held sideways. */
	beside?: boolean;
}

export type Key = [at: number, shot: Partial<Shot>];

/** The inner circles of the ring need room around the headline. */
export const fine = (radius: number) => Math.min(1, Math.max(0, (radius - 190) / 40));

const FULL: Room = { left: 0, top: 0, width: 1, height: 1 };

/** The outline of the console, and what stands highest on it: the housing of the display and the four knobs. */
const along = (n: number, from: [number, number], to: [number, number], lift = 0) =>
	Array.from({ length: n }, (_, i) => ({ x: from[0] + ((to[0] - from[0]) * i) / (n - 1), y: from[1] + ((to[1] - from[1]) * i) / (n - 1), lift }));
const OUTLINE = [
	...along(15, [100, 20], [1700, 20]),
	...along(14, [88, 60], [88, 1400]),
	...along(14, [1714, 60], [1714, 1400]),
	...along(15, [100, 1440], [1700, 1440]),
	...along(8, [337, 88], [1078, 88], 46),
	...KNOBS.map(({ x }) => ({ x, y: 184, lift: 70 }))
];

/** The highest and the leftmost points of the console in the window, in CSS pixels, as the stage would draw it. */
function reach(shot: Shot, { w, h }: Size): { top: number; left: number } {
	const [e, a] = [(shot.elevation * Math.PI) / 180, (shot.azimuth * Math.PI) / 180];
	const distance = h / (2 * Math.tan((shot.lens * Math.PI) / 360) * shot.zoom);
	const far = { top: Infinity, left: Infinity };
	for (const point of OUTLINE) {
		const [x, y, z] = [point.x - shot.x, point.lift - shot.lift, point.y - shot.y];
		const depth = distance - (x * Math.sin(a) * Math.cos(e) + y * Math.sin(e) + z * Math.cos(a) * Math.cos(e));
		if (depth < 1) continue;
		const scale = (shot.zoom * distance) / depth;
		const left = shot.left + (x * Math.cos(a) - z * Math.sin(a)) * scale;
		const top = shot.top - (y * Math.cos(e) - Math.sin(e) * (x * Math.sin(a) + z * Math.cos(a))) * scale;
		if (left > -20 && left < w + 20) far.top = Math.min(far.top, top);
		if (top > 40 && top < h + 20) far.left = Math.min(far.left, left);
	}
	return far;
}

/** Brings the console close to the words of its scene, never behind them, even if it has to be drawn smaller. */
function clear(keys: Key[], size: Size, room: Room, beside: boolean): Key[] {
	let carried = STILL;
	const held = keys.filter(([at]) => at < 0.7).map(([, shot]) => (carried = { ...carried, ...shot }));
	let [down, aside, less] = [0, 0, 1];
	const overlap = () =>
		Math.max(
			...held.map((shot) => {
				const { top, left } = reach({ ...shot, top: shot.top + down, left: shot.left + aside, zoom: shot.zoom * less }, size);
				return beside ? room.left - left : room.top - top;
			})
		);
	const near = overlap();
	if (beside) aside = Math.max(-room.width * 0.1, Math.min(room.left + room.width * 0.84 - (held[0]?.left ?? 0), near));
	else down = near > 0 ? Math.min(room.height * 0.14, near) : Math.min(0, (near + room.height * 0.06) * 0.8);
	for (let i = 0; i < 48 && overlap() > 1; i++) less *= 0.96;
	const [first, ...others] = keys;
	if (!first) return keys;
	const { top = 0, left = 0, zoom = 1 } = first[1];
	return [[first[0], { ...first[1], top: top + down, left: left + aside, zoom: zoom * less }], ...others];
}

/**
 * The same film for a phone, a tablet held upright or a narrow window. Every object is measured against the room
 * under its own words, so that it is as large as it can be and never behind them.
 */
export function narrowKeys({ w, h }: Size, { ring, rooms, beside = false, edge: waits = 0.88, unit }: Layout): Record<Scene, Key[]> {
	const edge = h * waits;
	const middle = w / 2;
	/** Large enough for `across` units of the drawing to fill the width of the room, and `deep` its height. */
	const fit = (scene: Scene, across: number, deep: number) => {
		const { width, height } = rooms[scene] ?? FULL;
		return Math.min(width / across, height / deep);
	};
	const at = (scene: Scene, u: number, v: number) => {
		const { left, top, width, height } = rooms[scene] ?? FULL;
		return { left: left + width * u, top: top + height * v };
	};
	/* Wide and long enough to hide the words of the opening when it slides over them. */
	const cover = Math.max((w * 1.04) / 1630, (edge - 56) / 1410);
	const knob = { ringX: KNOBS[2]?.x ?? 0, ringY: 223, ringLift: 1.5, ringTilt: 0, ringTurn: 0 };
	const gone = { x: 901, y: 20, left: middle, top: h * 1.45 };
	const dark = { display: 0, keys: 1, pads: 1, rings: 0, encoder: 0, record: 0, switches: 0 };
	const bright = { display: 1, rings: 1, encoder: 1, record: 1, switches: 1 };
	const first = ring ?? { left: middle, top: h * 0.4, radius: w * 0.33 };
	const last = { zoom: beside ? (w * 0.6) / 1630 : fit('download', 1740, 1150), elevation: 44, azimuth: 0, lens: 20, sweep: 0 };
	const scenes: Record<Scene, Key[]> = {
		opening: [
			[0, { ...STILL, ringLeft: first.left, ringTop: first.top, ringRadius: first.radius, ringLines: fine(first.radius), ringAlpha: 1, x: 901, y: 20, zoom: unit ?? cover, left: middle, top: edge, comeX: -5.2, comeY: 6.4, comeZ: -1 }],
			[0.2, { zoom: cover, top: edge - (edge - 56) * 0.55 }],
			[0.36, { top: 56 }],
			[0.42, { ringAlpha: 0 }],
			[0.5, { y: 260, top: h * 0.3, elevation: 82 }]
		],
		voice: [
			[0, { x: 430, y: 620, lift: 0, zoom: fit('voice', 690, 760), ...at('voice', 0.56, 0.5), elevation: 38, azimuth: -16, lens: 16, ringAlpha: 0, sound: 0, sweep: 0 }],
			[0.24, { sound: 1 }],
			[0.66, { azimuth: -7, sweep: 20 }],
			[0.84, { x: 290, y: 900, lift: 30, zoom: fit('faders', 300, 420), elevation: 30, azimuth: 16, sound: 0 }]
		],
		faders: [
			[0, { x: 330, y: 960, lift: 20, zoom: fit('faders', 240, 330), ...at('faders', 0.5, 0.58), elevation: 24, azimuth: 36, lens: 32, sweep: -30, sound: 0 }],
			[0.3, { azimuth: 27 }],
			[0.66, { azimuth: 20, elevation: 26, sweep: 20 }],
			[0.86, { x: 900, y: 560, lift: 20, zoom: fit('mixes', 420, 480), azimuth: 0, elevation: 30, sweep: 10 }]
		],
		mixes: [
			[0, { x: 1440, y: 232, lift: 16, zoom: fit('mixes', 270, 300), ...at('mixes', beside ? 0.74 : 0.5, beside ? 0.3 : 0.5), elevation: 34, azimuth: -22, lens: 22, ...knob, ringLaid: 1, ringGather: 0, ringLines: 0, ringAround: 68, ringAlpha: 0, sweep: 0 }],
			[0.2, { azimuth: -15, elevation: 37, ringAlpha: 1 }],
			[0.66, { azimuth: 8, elevation: 41 }],
			[0.84, { x: 1440, y: 640, zoom: fit('pads', 480, 700), azimuth: 18, elevation: 36, ringAlpha: 0 }]
		],
		pads: [
			[0, { x: 1445, y: 930, lift: 8, zoom: fit('pads', 450, 640), ...at('pads', beside ? 0.72 : 0.5, beside ? 0.64 : 0.58), elevation: 36, azimuth: 26, lens: 32, studio: 0.9, pads: 0.8, sweep: 40 }],
			[0.22, { azimuth: 20, studio: 0.6, pads: 0.72 }],
			[0.66, { azimuth: 10, elevation: 38, studio: 0.6, pads: 0.72 }],
			[0.86, { x: 800, y: 700, zoom: fit('record', 700, 700), azimuth: -10, elevation: 34, studio: 0.9, pads: 1 }]
		],
		record: [
			[0, { x: 300, y: 390, lift: 8, zoom: fit('record', 290, 300), ...at('record', 0.48, 0.56), elevation: 24, azimuth: -30, lens: 24, studio: 1, sweep: -20 }],
			[0.64, { azimuth: -18, elevation: 27, sweep: 20 }],
			[0.84, { x: 560, y: 330, zoom: fit('app', 900, 900), elevation: 42, azimuth: -6, lens: 20 }]
		],
		app: [
			[0, { x: 707, y: 317, lift: 36, zoom: fit('app', 800, 620), ...at('app', beside ? 0.6 : 0.5, 0.5), elevation: 56, azimuth: -5, lens: 17, sweep: 0 }],
			[0.3, { elevation: 60, azimuth: 0 }],
			[0.78, { elevation: 64 }],
			[0.92, { x: 901, y: 728, zoom: fit('setup', 1750, 1300), ...at('setup', 0.5, 0.5) }]
		],
		setup: [
			[0, { x: 901, y: 728, lift: 0, zoom: fit('setup', 1690, 1250), ...at('setup', 0.5, 0.47), elevation: 54, azimuth: -14, lens: 20 }],
			[0.3, { azimuth: -7, display: 0, keys: 0, pads: 0, rings: 0, encoder: 0, record: 0, switches: 0, studio: 0.85 }],
			[0.42, { azimuth: -4 }],
			[0.66, { azimuth: 7, elevation: 58, display: 1, keys: 1, pads: 1, rings: 1, encoder: 1, record: 1, switches: 1, studio: 1 }],
			[0.86, { x: 900, y: 760, zoom: fit('apps', 900, 800), azimuth: 14, elevation: 34 }]
		],
		apps: [
			[0, { x: 905, y: 800, lift: 14, zoom: fit('apps', 560, 540), ...at('apps', beside ? 0.66 : 0.5, 0.58), elevation: 36, azimuth: 16, lens: 22, sweep: 24, names: 0 }],
			[0.18, { names: beside ? 0 : 1 }],
			[0.64, { azimuth: 6, elevation: 38, sweep: -20 }],
			[0.76, { names: 0 }],
			[0.97, { ...gone, lift: 0, elevation: 32, azimuth: 0, zoom: last.zoom * 1.3 }]
		],
		download: [
			[0, { ...gone, ...last, ...dark }],
			[0.49, {}],
			[0.62, { top: at('download', 0.5, 0.05).top }],
			[0.63, {}],
			[0.7, bright],
			[0.9, {}],
			[0.99, gone]
		]
	};
	for (const scene of ['voice', 'faders', 'mixes', 'pads', 'record', 'app', 'setup', 'apps'] as const) scenes[scene] = clear(scenes[scene], { w, h }, rooms[scene] ?? FULL, beside);
	return scenes;
}
