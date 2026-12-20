import { KNOBS } from './model.ts';
import { come, fill, fine, GUEST_SIDE, OUTLINE, PADS_SIDE, project, rim, spread, WHOLE, type Key, type Layout, type Point, type Room, type Size } from './narrow.ts';
import type { Scene } from './scenes.ts';
import { STILL } from './shot.ts';

const FULL: Room = { left: 0, top: 0, width: 1, height: 1 };

/** Brings the console close to the words of its scene, never behind them, even if it has to be drawn smaller. */
function clear(keys: Key[], size: Size, room: Room): Key[] {
	let carried = STILL;
	const held = keys.filter(([at]) => at < 0.7).map(([, shot]) => (carried = { ...carried, ...shot }));
	let [down, less] = [0, 1];
	const overlap = () =>
		Math.max(
			...held.map((shot) => {
				const seen = OUTLINE.flatMap((point) => project({ ...shot, top: shot.top + down, zoom: shot.zoom * less }, size, point) ?? []);
				return room.top - Math.min(...seen.filter(({ left }) => left > -20 && left < size.w + 20).map(({ top }) => top));
			})
		);
	const near = overlap();
	down = near > 0 ? Math.min(room.height * 0.14, near) : Math.min(0, (near + room.height * 0.06) * 0.8);
	for (let i = 0; i < 48 && overlap() > 1; i++) less *= 0.96;
	const [first, ...others] = keys;
	if (!first) return keys;
	const { top = 0, zoom = 1 } = first[1];
	return [[first[0], { ...first[1], top: top + down, zoom: zoom * less }], ...others];
}

/**
 * What is mixed into the wide film between the square and 1.3 times as wide as high: each object is measured against
 * the room under its words. An upright window has its own film, in `narrow.ts`.
 */
export function squareKeys({ w, h }: Size, { ring, rooms, edge: waits = 0.88, unit }: Layout): Record<Scene, Key[]> {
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
	const last = { zoom: fit('download', 1740, 1150), elevation: 44, azimuth: 0, lens: 20, sweep: 0 };
	const sent = rooms.everywhere ?? { left: 0, top: h * 0.4, width: w, height: h * 0.6 };
	const box = { left: sent.left + w * 0.04, top: sent.top + 8, width: sent.width - w * 0.08, height: Math.max(80, sent.height - 16) };
	const out = (azimuth: number, elevation: number, around: number) => fill({ x: 901, y: 728, lift: 0, elevation, azimuth, lens: 20 }, [...WHOLE, ...rim(around)], box, { w, h }, [0.5, 0.5]);
	/** A side of the console under the words, its rear clear of them. */
	const side = (scene: Scene, points: Point[], x: number, [from, across]: [number, number], deep: number) => {
		const { top, height } = rooms[scene] ?? { left: 0, top: h * 0.4, width: w, height: h * 0.6 };
		const air = h * 0.03;
		return (azimuth: number, elevation: number) => fill({ x, y: 800, lift: 8, elevation, azimuth, lens: 24 }, points, { left: w * from, top: top + air, width: w * across, height: Math.max(80, (height - air) * deep) }, { w, h }, [0.5, 0]);
	};
	const bank = side('obs', PADS_SIDE, 1445, [0.08, 0.84], 1);
	const strip = side('guests', GUEST_SIDE, 461, [0.08, 0.84], 1.15);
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
			[0, { x: 1440, y: 232, lift: 16, zoom: fit('mixes', 270, 300), ...at('mixes', 0.5, 0.5), elevation: 34, azimuth: -22, lens: 22, ...knob, ringLaid: 1, ringGather: 0, ringLines: 0, ringAround: 68, ringAlpha: 0, sweep: 0 }],
			[0.2, { azimuth: -15, elevation: 37, ringAlpha: 1 }],
			[0.66, { azimuth: 8, elevation: 41 }],
			[0.84, { x: 1440, y: 640, zoom: fit('pads', 480, 700), azimuth: 18, elevation: 36, ringAlpha: 0 }]
		],
		pads: [
			[0, { x: 1445, y: 930, lift: 8, zoom: fit('pads', 450, 640), ...at('pads', 0.5, 0.58), elevation: 36, azimuth: 26, lens: 32, studio: 0.9, pads: 0.8, sweep: 40 }],
			[0.22, { azimuth: 20, studio: 0.6, pads: 0.72 }],
			[0.66, { azimuth: 10, elevation: 38, studio: 0.6, pads: 0.72 }],
			[0.86, { ...bank(-12, 42), studio: 0.7, pads: 1 }]
		],
		obs: [
			[0, { ...bank(-10, 44), studio: 0.5, pads: 1, sweep: 20 }],
			[0.4, { ...bank(-2, 46) }],
			[0.76, { ...bank(8, 46), sweep: -20 }],
			[0.95, { ...out(16, 40, 760), studio: 1, sweep: 0 }]
		],
		everywhere: [
			[0, { ...out(12, 38, 760), ...spread(760), ringAlpha: 0 }],
			[0.2, { ringAlpha: 1 }],
			[0.7, { ...out(-6, 34, 1050), ...spread(1050) }],
			[0.86, { ringAlpha: 0 }]
		],
		guests: [
			[0, { ...strip(-20, 36), ...come, ringAlpha: 0, sweep: -20 }],
			[0.16, { ringAlpha: 1 }],
			[0.68, { ...strip(-6, 40), sweep: 20 }],
			[0.86, { x: 380, y: 520, zoom: fit('record', 420, 440), azimuth: -20, elevation: 32, ringAlpha: 0 }]
		],
		record: [
			[0, { x: 300, y: 390, lift: 8, zoom: fit('record', 290, 300), ...at('record', 0.48, 0.56), elevation: 24, azimuth: -30, lens: 24, studio: 1, sweep: -20 }],
			[0.64, { azimuth: -18, elevation: 27, sweep: 20 }],
			[0.84, { x: 560, y: 330, zoom: fit('app', 900, 900), elevation: 42, azimuth: -6, lens: 20 }]
		],
		app: [
			[0, { x: 707, y: 317, lift: 61, zoom: fit('app', 800, 620), ...at('app', 0.5, 0.5), elevation: 60, azimuth: -5, lens: 17, sweep: 0 }],
			[0.3, { elevation: 68, azimuth: 0 }],
			[0.78, { elevation: 74 }],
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
			[0, { x: 905, y: 800, lift: 14, zoom: fit('apps', 560, 540), ...at('apps', 0.5, 0.58), elevation: 36, azimuth: 16, lens: 22, sweep: 24, names: 0 }],
			[0.18, { names: 1 }],
			[0.64, { azimuth: 6, elevation: 38, sweep: -20 }],
			[0.76, { names: 0 }],
			[0.97, { ...gone, lift: 0, elevation: 32, azimuth: 0, zoom: last.zoom * 1.3, sweep: 0 }]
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
	for (const scene of ['voice', 'faders', 'mixes', 'pads', 'record', 'app', 'setup', 'apps'] as const) scenes[scene] = clear(scenes[scene], { w, h }, rooms[scene] ?? FULL);
	return scenes;
}
