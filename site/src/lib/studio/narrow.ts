import { KNOBS, lean, table } from './model.ts';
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
	/** The whole film composed for a narrow window, whatever its proportions. */
	upright?: boolean;
	/** The words stand beside the picture: a phone held sideways. */
	beside?: boolean;
}

export type Key = [at: number, shot: Partial<Shot>];

/** A point of the console: a place on the drawing, and its height above the top of the body. */
export interface Point {
	x: number;
	y: number;
	lift: number;
}

type Pose = Pick<Shot, 'x' | 'y' | 'lift' | 'elevation' | 'azimuth' | 'lens'>;
type Placed = Pose & Pick<Shot, 'zoom' | 'left' | 'top'>;

/** The inner circles of the ring need room around the headline. */
export const fine = (radius: number) => Math.min(1, Math.max(0, (radius - 190) / 40));
/** Longest bars of the ring, in radii. */
export const REACH = 1.45;

export const along = (n: number, from: [number, number], to: [number, number], lift = 0): Point[] =>
	Array.from({ length: n }, (_, i) => ({ x: from[0] + ((to[0] - from[0]) * i) / (n - 1), y: from[1] + ((to[1] - from[1]) * i) / (n - 1), lift }));
const area = (left: number, top: number, right: number, foot: number, lift = 0): Point[] => [
	...along(4, [left, top], [right, top], lift),
	...along(4, [left, foot], [right, foot], lift)
];

const FRAME = along(8, [350, 122], [1063, 122], lean(122));
/** The outline of the console, and what stands highest on it: the back of the display and the four knobs. */
export const OUTLINE: Point[] = [
	...along(15, [165, 78], [1636, 78]),
	...along(15, [165, 20], [1636, 20], -44),
	...along(14, [88, 100], [88, 1380]),
	...along(14, [1714, 100], [1714, 1380]),
	...along(15, [150, 1442], [1652, 1442]),
	...FRAME,
	...KNOBS.map(({ x }) => ({ x, y: 184, lift: 70 }))
];
/** The whole console, down to the table. */
export const WHOLE: Point[] = [...OUTLINE, ...along(8, [150, 1442], [1652, 1442], table(1442)), ...along(2, [110, 60], [1692, 60], table(60))];
export const DISPLAY: Point[] = [...FRAME, ...along(8, [337, 519], [1076, 519])];
/** What each scene shows from close. The voice needs room at the left of its key: it comes from beyond the window. */
export const VOICE: Point[] = [...DISPLAY, { x: -90, y: 700, lift: 0 }, { x: 297, y: 900, lift: 0 }];
const FADER = area(226, 690, 372, 1230, 60);
const KNOB_ROW = area(1112, 150, 1669, 296, 70);
export const PADS = area(1258, 534, 1631, 1290, 17);
/** The strip of the guest, with the key that says who it is, and its neighbours. */
export const GUEST = area(236, 540, 700, 1180, 60);
/** The rear of the console as seen behind the strips and behind the pads: what must stay under the words. */
const rearOf = (from: number, to: number): Point[] => [...along(4, [from, 122], [to, 122], lean(122)), ...KNOBS.filter(({ x }) => x > from && x < to + 600).map(({ x }) => ({ x, y: 184, lift: 70 }))];
export const GUEST_SIDE = [...along(4, [350, 122], [900, 122], lean(122)), ...GUEST];
export const PADS_SIDE = [...rearOf(760, 1063), ...PADS];
export const RECORD = [...DISPLAY, ...area(150, 330, 282, 474, 20), ...area(263, 562, 331, 630, 13)];
export const STRIPS = area(714, 540, 1200, 1180, 60);

/** The ring laid on the table around the whole console, its circles leaving it: the sound sent out. */
export const spread = (around: number): Partial<Shot> => ({
	ringLaid: 1,
	ringX: 901,
	ringY: 728,
	ringLift: table(728) + 2,
	ringTilt: -(Math.atan(table(1) - table(0)) * 180) / Math.PI,
	ringTurn: 0,
	ringAround: around,
	ringLines: 1,
	ringGather: -1
});

/** The ring around the key of the guest, its circles coming to it: a voice from far away that lands on a channel. */
export const come: Partial<Shot> = { ringLaid: 1, ringX: 461, ringY: 596, ringLift: 3, ringTilt: 0, ringTurn: 0, ringAround: 120, ringLines: 1, ringGather: 1 };

/** How far its circles go, in radii: the largest fades out there. */
const WAVES = 1.68;

/** The ends of that ring and its circles: the front and the rear, and the sides when they must stay in the window. */
export const rim = (around: number, sides = true): Point[] => {
	const reach = around * WAVES;
	const at = (x: number, y: number): Point => ({ x, y, lift: table(y) });
	return [at(901, 728 - reach), at(901, 728 + reach), ...(sides ? [at(901 - reach, 728), at(901 + reach, 728)] : [])];
};

/** Where a point of the console lands in the window, in CSS pixels, as the stage would draw it. `null` behind the camera. */
export function project(shot: Placed, { h }: Size, point: Point): { left: number; top: number } | null {
	const [e, a] = [(shot.elevation * Math.PI) / 180, (shot.azimuth * Math.PI) / 180];
	const distance = h / (2 * Math.tan((shot.lens * Math.PI) / 360) * shot.zoom);
	const [x, y, z] = [point.x - shot.x, point.lift - shot.lift, point.y - shot.y];
	const depth = distance - (x * Math.sin(a) * Math.cos(e) + y * Math.sin(e) + z * Math.cos(a) * Math.cos(e));
	if (depth < 1) return null;
	const scale = (shot.zoom * distance) / depth;
	return {
		left: shot.left + (x * Math.cos(a) - z * Math.sin(a)) * scale,
		top: shot.top - (y * Math.cos(e) - Math.sin(e) * (x * Math.sin(a) + z * Math.cos(a))) * scale
	};
}

/** The box of the window that holds every point. */
export function bounds(shot: Placed, size: Size, points: Point[]): Room {
	const found = points.flatMap((point) => project(shot, size, point) ?? []);
	const [left, top] = [Math.min(...found.map((p) => p.left)), Math.min(...found.map((p) => p.top))];
	return { left, top, width: Math.max(...found.map((p) => p.left)) - left, height: Math.max(...found.map((p) => p.top)) - top };
}

/**
 * Places the camera so that a subject fills a box of the window without leaving it, whatever the perspective makes of
 * it. `lean` says where it stands in the room that is left: 0 at the left or at the top, 1 at the right or at the foot.
 */
export function fill(pose: Pose, points: Point[], box: Room, size: Size, lean: [x: number, y: number] = [0.5, 0.5]): Placed {
	const placed: Placed = { ...pose, zoom: box.width / 3000, left: box.left + box.width / 2, top: box.top + box.height / 2 };
	for (let i = 0; i < 24; i++) {
		const { width, height } = bounds(placed, size, points);
		placed.zoom *= Math.min(1.6, box.width / width, box.height / height);
	}
	const { left, top, width, height } = bounds(placed, size, points);
	placed.left += box.left + (box.width - width) * lean[0] - left;
	placed.top += box.top + (box.height - height) * lean[1] - top;
	return placed;
}

/** The whole console in a box: seen from as high as its width allows, from lower where the box is not high enough. */
function stand(azimuth: number, box: Room, size: Size, lean: number): Placed {
	const at = (elevation: number) => fill({ x: 901, y: 728, lift: 0, elevation, azimuth, lens: 20 }, WHOLE, box, size, [0.5, lean]);
	let elevation = 54;
	while (elevation > 26 && bounds(at(elevation), size, WHOLE).width < box.width * 0.985) elevation -= 2;
	return at(elevation);
}

const inset = ({ left, top, width, height }: Room, x: number, y: number, foot = y): Room => ({ left: left + x, top: top + y, width: width - 2 * x, height: Math.max(80, height - y - foot) });

/** Brings what stands above a subject under the words of its scene, even if it has to be drawn smaller. */
function clear(shots: Placed[], size: Size, room: Room, beside: boolean): Placed[] {
	let [down, aside, less] = [0, 0, 1];
	const moved = (shot: Placed): Placed => ({ ...shot, top: shot.top + down, left: shot.left + aside, zoom: shot.zoom * less });
	const overlap = () =>
		Math.max(
			...shots.map((shot) => {
				const seen = WHOLE.flatMap((point) => project(moved(shot), size, point) ?? []);
				return beside
					? room.left - Math.min(...seen.filter(({ top }) => top > 40 && top < size.h + 20).map(({ left }) => left))
					: room.top - Math.min(...seen.filter(({ left }) => left > -20 && left < size.w + 20).map(({ top }) => top));
			})
		);
	const near = overlap();
	if (near <= 0) return shots;
	if (beside) aside = Math.min(room.width * 0.16, near);
	else down = Math.min(room.height * 0.12, near);
	for (let i = 0; i < 48 && overlap() > 1; i++) less *= 0.97;
	/* Beside its words there may be no room to come close: the console is seen whole, from the same side. */
	if (beside && less < 0.85) return shots.map((shot) => stand(shot.azimuth, inset(room, size.w * 0.04, 4), size, 0.4));
	return shots.map(moved);
}

/**
 * The same film for a phone, a tablet held upright or a narrow window. Between two scenes the console is whole, and
 * the words of the next one come; then the camera goes to its subject, measured against the room these words leave:
 * whole, and as large as it can be.
 */
export function narrowKeys(size: Size, { ring, rooms, beside = false, edge: waits = 0.8, unit }: Layout): Record<Scene, Key[]> {
	const { w, h } = size;
	const room = (scene: Scene): Room => rooms[scene] ?? { left: 0, top: h * 0.36, width: w, height: h * 0.58 };
	const air = Math.max(12, w * 0.04);
	const middle = w / 2;
	/** The console, whole, between the words of a scene and those of the next one. */
	const whole = (azimuth: number, from: Scene, to: Scene): Placed => {
		const [a, b] = [room(from), room(to)];
		const [left, top] = [Math.max(a.left, b.left), Math.max(a.top, b.top)];
		const box = { left, top, width: w - left, height: Math.min(a.top + a.height, b.top + b.height) - top };
		return stand(azimuth, inset(box, air, 4), size, 0.4);
	};
	/** Two views of the same subject: where the camera arrives, and where its slow move ends. */
	const close = (scene: Scene, points: Point[], first: Pose, last: Partial<Pose>, lean?: [number, number], foot = 8): [Placed, Placed] => {
		const { left, top, width, height } = inset(room(scene), air, 8, foot);
		const box = { left: left + width * 0.07, top: top + height * 0.07, width: width * 0.86, height: height * 0.86 };
		return clear([first, { ...first, ...last }].map((pose) => fill(pose, points, box, size, lean)), size, room(scene), beside) as [Placed, Placed];
	};

	const knob = { ringX: KNOBS[2]?.x ?? 0, ringY: 223, ringLift: 1.5, ringTilt: 0, ringTurn: 0 };
	const gone = { x: 901, y: 20, left: middle, top: h * 1.45 };
	const dark = { display: 0, keys: 1, pads: 1, rings: 0, encoder: 0, record: 0, switches: 0 };
	const bright = { display: 1, rings: 1, encoder: 1, record: 1, switches: 1 };
	const first = ring ?? { left: middle, top: h * 0.4, radius: w * 0.33 };
	const last = stand(4, inset(room('download'), air, 6), size, 0.3);

	/* It turns slowly while it is whole, so that each notch of a wheel moves something. */
	const between = (from: Scene, to: Scene, first: number, last: number): [Placed, Placed] => [whole(first, from, to), whole(last, from, to)];
	const toVoice = between('opening', 'voice', 8, -2);
	const toFaders = between('voice', 'faders', 4, 13);
	const toMixes = between('faders', 'mixes', 6, -6);
	const toPads = between('mixes', 'pads', 4, 13);
	const toObs = between('pads', 'obs', 4, -4);
	const toEverywhere = between('obs', 'everywhere', 4, -5);
	const toGuests = between('everywhere', 'guests', 4, -8);
	const toRecord = between('guests', 'record', 2, -10);
	const toApp = between('record', 'app', -12, -4);
	const toSetup = between('app', 'setup', 2, -8);
	const toApps = between('setup', 'apps', 13, 17);
	const toEnd = between('apps', 'apps', 4, -5);
	const voice = close('voice', VOICE, { x: 480, y: 500, lift: 0, elevation: 42, azimuth: -24, lens: 22 }, { azimuth: -14 });
	const faders = close('faders', FADER, { x: 299, y: 960, lift: 20, elevation: 30, azimuth: 38, lens: 30 }, { azimuth: 26, elevation: 34 });
	const mixes = close('mixes', KNOB_ROW, { x: 1390, y: 223, lift: 20, elevation: 38, azimuth: -20, lens: 24 }, { azimuth: 4, elevation: 42 }, [0.5, 0.2]);
	const pads = close('pads', PADS, { x: 1445, y: 930, lift: 8, elevation: 42, azimuth: 20, lens: 30 }, { azimuth: 8 });
	const obs = close('obs', PADS, { x: 1445, y: 930, lift: 8, elevation: 54, azimuth: -12, lens: 28 }, { azimuth: 4, elevation: 58 });
	const guests = close('guests', GUEST, { x: 461, y: 860, lift: 14, elevation: 38, azimuth: -20, lens: 26 }, { azimuth: -8, elevation: 42 });
	const record = close('record', RECORD, { x: 400, y: 380, lift: 10, elevation: 32, azimuth: -56, lens: 38 }, { azimuth: -42, elevation: 35 }, [0.5, 0.35]);
	const app = close('app', DISPLAY, { x: 707, y: 317, lift: 61, elevation: 62, azimuth: -10, lens: 17 }, { azimuth: 6, elevation: 70 }, [0.5, 0.2]);
	const apps = close('apps', STRIPS, { x: 957, y: 860, lift: 14, elevation: 40, azimuth: 18, lens: 24 }, { azimuth: 6 });
	/** The console whole, with the front and the rear of its ring: the sides may leave the window. */
	const out = (azimuth: number, elevation: number, around: number) =>
		fill({ x: 901, y: 728, lift: 0, elevation, azimuth, lens: 24 }, [...WHOLE, ...rim(around, false)], inset(room('everywhere'), air, 8), size, [0.5, 0.45]);

	/* The console comes into the ring, which grows around it until its bars touch the sides of the window. */
	const meeting = room('opening');
	const met = fill({ x: 901, y: 728, lift: 0, elevation: 72, azimuth: -10, lens: 26 }, WHOLE, inset(meeting, air, meeting.height * 0.1), size);
	const seen = bounds(met, size, WHOLE);
	const halo = {
		ringLeft: seen.left + seen.width / 2,
		ringTop: seen.top + seen.height / 2,
		ringRadius: Math.min(Math.hypot(Math.min(w, 2 * (w - seen.left - seen.width / 2)) / 2, seen.height / 2), meeting.height / 2 + 24) / REACH,
		ringLines: 0
	};

	const scenes: Record<Scene, Key[]> = {
		opening: [
			[0, { ...STILL, ringLeft: first.left, ringTop: first.top, ringRadius: first.radius, ringLines: fine(first.radius), ringAlpha: 1, x: 901, y: 20, zoom: unit ?? (w * 0.92) / 1630, left: middle, top: h * waits, ...(beside ? { comeX: -6, comeY: 0.6, comeZ: 7.5 } : { comeX: -9, comeY: 1.2, comeZ: 5 }), comeLoud: 1 }],
			[0.4, { ...met, ...halo }],
			[0.66, { azimuth: 8, elevation: 66 }],
			[0.78, { ringAlpha: 0 }],
			[0.9, toVoice[0]]
		],
		voice: [
			[0.06, { ...toVoice[1], ringAlpha: 0, sound: 0, sweep: 0 }],
			[0.12, { sound: 0 }],
			[0.28, voice[0]],
			[0.34, { sound: 1 }],
			[0.66, { ...voice[1], sweep: 20 }],
			[0.72, { sound: 0 }],
			[0.86, toFaders[0]]
		],
		faders: [
			[0.06, { ...toFaders[1], sweep: -30 }],
			[0.28, faders[0]],
			[0.66, { ...faders[1], sweep: 20 }],
			[0.86, { ...toMixes[0], sweep: 10 }]
		],
		mixes: [
			[0.06, { ...toMixes[1], ...knob, ringLaid: 1, ringGather: 0, ringLines: 0, ringAround: 68, ringAlpha: 0, sweep: 0 }],
			[0.28, { ...mixes[0], ringAlpha: 1 }],
			[0.66, mixes[1]],
			[0.74, { ringAlpha: 0 }],
			[0.86, toPads[0]]
		],
		pads: [
			[0.06, { ...toPads[1], studio: 0.9, pads: 0.8, sweep: 40 }],
			[0.26, { ...pads[0], studio: 0.6, pads: 0.72 }],
			[0.66, { ...pads[1], studio: 0.6, pads: 0.72 }],
			[0.86, { ...toObs[0], studio: 0.8, pads: 1 }]
		],
		obs: [
			[0.06, { ...toObs[1], sweep: 20 }],
			[0.26, { ...obs[0], studio: 0.5, pads: 1 }],
			[0.74, { ...obs[1], sweep: -20 }],
			[0.88, { ...toEverywhere[0], studio: 1 }]
		],
		everywhere: [
			[0.06, { ...toEverywhere[1], ...spread(700), ringAlpha: 0, sweep: 0 }],
			[0.28, { ...out(-8, 56, 760), ...spread(760), ringAlpha: 1 }],
			[0.7, { ...out(6, 60, 900), ...spread(900), sweep: 20 }],
			[0.86, { ...toGuests[0], ringAlpha: 0 }]
		],
		guests: [
			[0.06, { ...toGuests[1], ...come, ringAlpha: 0, sweep: 0 }],
			[0.28, { ...guests[0], ringAlpha: 1 }],
			[0.66, { ...guests[1], sweep: 20 }],
			[0.74, { ringAlpha: 0 }],
			[0.86, toRecord[0]]
		],
		record: [
			[0.06, { ...toRecord[1], sweep: -20 }],
			[0.28, record[0]],
			[0.66, { ...record[1], sweep: 20 }],
			[0.86, toApp[0]]
		],
		app: [
			[0.04, { ...toApp[1], sweep: 0 }],
			[0.2, app[0]],
			[0.78, app[1]],
			[0.92, toSetup[0]]
		],
		setup: [
			[0.04, toSetup[1]],
			[0.3, { ...whole(-1, 'setup', 'setup'), display: 0, keys: 0, pads: 0, rings: 0, encoder: 0, record: 0, switches: 0, studio: 0.85 }],
			[0.42, whole(3, 'setup', 'setup')],
			[0.66, { ...whole(11, 'setup', 'setup'), display: 1, keys: 1, pads: 1, rings: 1, encoder: 1, record: 1, switches: 1, studio: 1 }],
			[0.86, toApps[0]]
		],
		apps: [
			[0.06, { ...toApps[1], sweep: 24, names: 0 }],
			[0.28, { ...apps[0], names: 1 }],
			[0.66, { ...apps[1], sweep: -20 }],
			[0.74, { names: 0 }],
			[0.86, { ...toEnd[0], sweep: 0 }],
			[0.99, toEnd[1]]
		],
		download: [
			[0.022, { ...last, ...gone, ...dark, sweep: 0 }],
			[0.49, {}],
			[0.62, { ...last, azimuth: -4 }],
			[0.63, {}],
			[0.7, bright],
			[0.9, { azimuth: 4 }],
			[0.99, gone]
		]
	};
	return scenes;
}
