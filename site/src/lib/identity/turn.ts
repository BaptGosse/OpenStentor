import knob from '../../../../assets/logo/sketches/open-knob.svg?raw';
import colours from '../../../../assets/logo/sketches/open-knob-in-colours.svg?raw';
import sound from '../../../../assets/logo/sketches/knob-turns-the-sound.svg?raw';
import mark from '../../../../assets/logo/openstentor-mark.svg?raw';
import voice from '../../../../assets/logo/openstentor-voice.svg?raw';
import { smooth } from '#lib/speech.ts';

/*
 * One drawing that becomes the next while its knob makes a turn. Every shape is read from the files: the sketches, the mark and the Voice.
 * The ring of each drawing is cut into as many pieces as the Voice has bars, so that a piece can be followed from the first sketch to the last sign.
 */

type Colour = readonly [number, number, number];

/** A piece of a ring, along a ray: where it is, in degrees clockwise from the pointer, where it begins and ends, and half its width at both ends. */
interface Piece {
	place: number;
	from: number;
	to: number;
	inner: number;
	outer: number;
	/** Radius of its corners, and how much its two ends are bent to follow a circle. */
	round: number;
	bend: readonly [number, number];
	colour: Colour;
}

interface Ring {
	pieces: Piece[];
	cap: { radius: number; fill: Colour; edge: Colour; width: number };
	pointer: { from: number; to: number; width: number };
}

const CENTRE = 256;
const REST = -45;
const rad = (degrees: number) => (degrees * Math.PI) / 180;
const mix = (a: number, b: number, t: number) => a + (b - a) * t;
const blend = (a: Colour, b: Colour, t: number): Colour => [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)];
const hex = (value: string): Colour => [1, 3, 5].map((at) => parseInt(value.slice(at, at + 2), 16)) as unknown as Colour;
const css = (colour: Colour) => `rgb(${colour.map(Math.round).join(' ')})`;
const placeOf = (x: number, y: number) => ((Math.atan2(y - CENTRE, x - CENTRE) * 180) / Math.PI - REST + 360) % 360;
const away = (x: number, y: number) => Math.hypot(x - CENTRE, y - CENTRE);

const BARS = [...voice.matchAll(/M([\d.]+) ([\d.]+)V([\d.]+)" stroke="(#\w+)"/g)].map(([, x, from, to, colour]) => ({ x: Number(x), half: (Number(to) - Number(from)) / 2, colour: hex(colour ?? '') }));
const WIDTH = Number(/viewBox="0 0 (\d+)/.exec(voice)?.[1] ?? 1);
/** The width of a bar of the Voice, its round ends included in its height. */
const THICK = Number(/stroke-width="([\d.]+)"/.exec(voice)?.[1] ?? 1);
export const PIECES = BARS.length;
/** Which bar of the mark each bar of the Voice comes from: they share their colour. */
const GROUPS = BARS.reduce<number[]>((found, bar, i) => [...found, i === 0 ? 0 : (found[i - 1] ?? 0) + (String(bar.colour) === String(BARS[i - 1]?.colour) ? 0 : 1)], []);

const STROKE = /d="M([\d.]+) ([\d.]+)(?:L([\d.]+) ([\d.]+)|A([\d.]+) [\d.]+ 0 \d \d ([\d.]+) ([\d.]+))"[^>]*?stroke="(#\w+)" stroke-width="([\d.]+)"/g;
/** Pieces of one arc overlap by this much, in degrees, so that no seam shows between them. */
const OVERLAP = 0.25;
/** A bar of the second sketch is a third of its arcs: the first has as many pieces as the third. */
const CUT = 21;
/** The knob of the first sketches has no edge: it gets one of its own colour, which a dark page can then light. */
const EDGE = 8;

/** A ring as its file draws it: its bars, or its arcs cut into as many pieces as asked. */
function ring(file: string, cut = 0): Ring {
	const strokes = [...file.matchAll(STROKE)].map((found) => found.slice(1));
	const pointer = strokes.pop()?.map(Number) ?? [];
	const arcs = strokes.filter((stroke) => stroke[4]).length;
	const elements = strokes.flatMap(([x = 0, y = 0, x2, y2, radius, ax, ay, colour = '', thickness = 0]): Piece[] => {
		const width = Number(thickness);
		const tint = hex(String(colour));
		if (!radius) {
			const [begin, end] = [away(Number(x), Number(y)), away(Number(x2), Number(y2))];
			return [{ place: placeOf(Number(x2), Number(y2)), from: begin - width / 2, to: end + width / 2, inner: width / 2, outer: width / 2, round: width / 2, bend: [0, 0], colour: tint }];
		}
		const [first, last] = [placeOf(Number(x), Number(y)), placeOf(Number(ax), Number(ay))];
		const count = cut / arcs;
		const size = (last - first) / count;
		const [from, to] = [Number(radius) - width / 2, Number(radius) + width / 2];
		return Array.from({ length: count }, (_, i) => {
			const start = first + i * size - (i ? OVERLAP : 0);
			const stop = first + (i + 1) * size + (i < count - 1 ? OVERLAP : 0);
			const half = rad((stop - start) / 2);
			return { place: (start + stop) / 2, from, to, inner: from * Math.sin(half), outer: to * Math.sin(half), round: 0, bend: [from * (1 - Math.cos(half)), to * (1 - Math.cos(half))], colour: tint };
		});
	});
	const [, radius = '0', fill = '', edge, width] = /<circle [^>]*r="([\d.]+)" fill="(#\w+)"(?: stroke="(#\w+)" stroke-width="([\d.]+)")?/.exec(file) ?? [];
	const [x = 0, y = 0, x2 = 0, y2 = 0] = pointer;
	return {
		pieces: BARS.map((_, i) => elements[elements.length === new Set(GROUPS).size ? (GROUPS[i] ?? 0) : Math.floor((i * elements.length) / PIECES)]).filter((piece) => piece !== undefined),
		cap: edge ? { radius: Number(radius), fill: hex(fill), edge: hex(edge), width: Number(width) } : { radius: Number(radius) - EDGE / 2, fill: hex(fill), edge: hex(fill), width: EDGE },
		pointer: { from: away(x, y), to: away(x2, y2), width: pointer.at(-1) ?? 0 }
	};
}

const MARK = ring(mark);
/** The mark comes first, as it is today. Its knob then turns back to the first sketch, and forward again. */
const RINGS = [MARK, ring(knob, CUT), ring(colours, CUT), ring(sound), MARK];
/** The last stop is the Voice. */
export const STOPS = RINGS.length + 1;
/** The turn of the knob between two stops, in degrees: once back, then forward, then far enough for the opening to be under it. */
export const TURNS: readonly number[] = [-360, 360, 360, 360, 135];

/**
 * Where a hand that turns the knob by some degrees leads from a moment. The way on and the way back are opposite turns, so a hand knows
 * which it wants, except at the first sketch: the knob came to it turning back, and there it only goes on.
 */
export function follow(moment: number, degrees: number): number {
	const step = Math.min(TURNS.length - 1, Math.floor(moment));
	const [way, before] = [TURNS[step] ?? 360, TURNS[step - 1]];
	const next = moment + degrees / way;
	if (next >= step) return Math.min(TURNS.length, next);
	if (before === undefined || before * way < 0) return step;
	return step + ((next - step) * way) / before;
}

/** How many degrees of the turn a piece needs once the pointer has passed it. */
const WAKE = 110;

/** The ring of the mark, opened and laid flat. */
const SPAN = (MARK.pieces.at(-1)?.place ?? 329) - (MARK.pieces[0]?.place ?? 31);
const MIDDLE = 196;
const LENGTH = 600;
const SCALE = LENGTH / WIDTH;

const point = (x: number, y: number, angle: number, u: number, v: number) => {
	const [c, s] = [Math.cos(rad(angle)), Math.sin(rad(angle))];
	return `${(x + u * c - v * s).toFixed(2)} ${(y + u * s + v * c).toFixed(2)}`;
};

/** The outline of a piece that stands at a point, turned towards an angle. */
function outline(x: number, y: number, angle: number, { from, to, inner, outer, round, bend }: Omit<Piece, 'place' | 'colour'>): string {
	const at = (u: number, v: number) => point(x, y, angle, u, v);
	const r = Math.max(0, Math.min(round, inner, outer));
	const corner = (u: number, v: number) => (r > 0.01 ? `A${r.toFixed(2)} ${r.toFixed(2)} 0 0 1 ${at(u, v)}` : `L${at(u, v)}`);
	const [low, high] = [from - bend[0], to - bend[1]];
	return [
		`M${at(low + r, -inner)}L${at(high - r, -outer)}`,
		corner(high, r - outer),
		outer - r > 0.01 ? `Q${at(high + 2 * bend[1], 0)} ${at(high, outer - r)}` : '',
		corner(high - r, outer),
		`L${at(low + r, inner)}`,
		corner(low, inner - r),
		inner - r > 0.01 ? `Q${at(low + 2 * bend[0], 0)} ${at(low, r - inner)}` : '',
		corner(low + r, -inner),
		'Z'
	].join('');
}

export interface Pose {
	/** One outline and one colour for each piece; empty where a piece lies exactly under its neighbour. */
	pieces: { d: string; fill: string }[];
	cap: { radius: number; fill: string; edge: string; width: number };
	pointer: { from: number; to: number; width: number; angle: number };
}

function turning(step: number, t: number): Pose {
	const [old, next] = [RINGS[step] ?? MARK, RINGS[step + 1] ?? MARK];
	const turn = TURNS[step] ?? 360;
	const passed = t * (360 + WAKE);
	const pieces = old.pieces.map((a, i) => {
		const b = next.pieces[i] ?? a;
		const way = turn < 0 ? 360 - (a.place + b.place) / 2 : (a.place + b.place) / 2;
		const own = smooth(way, way + WAKE, passed);
		const piece = {
			from: mix(a.from, b.from, own),
			to: mix(a.to, b.to, own),
			inner: mix(a.inner, b.inner, own),
			outer: mix(a.outer, b.outer, own),
			round: mix(a.round, b.round, own),
			bend: [mix(a.bend[0], b.bend[0], own), mix(a.bend[1], b.bend[1], own)] as const
		};
		return { d: outline(CENTRE, CENTRE, REST + mix(a.place, b.place, own), piece), fill: css(blend(a.colour, b.colour, smooth(0.25, 0.75, own))) };
	});
	const [cap, to] = [old.cap, next.cap];
	return {
		pieces,
		cap: { radius: mix(cap.radius, to.radius, smooth(to.radius > cap.radius ? 0.4 : 0, 1, t)), fill: css(blend(cap.fill, to.fill, t)), edge: css(blend(cap.edge, to.edge, t)), width: mix(cap.width, to.width, t) },
		pointer: { from: mix(old.pointer.from, next.pointer.from, t), to: mix(old.pointer.to, next.pointer.to, t), width: mix(old.pointer.width, next.pointer.width, t), angle: REST + turn * t }
	};
}

/** The ring turns until its opening is under the knob, then flattens into the Voice while the knob goes. */
function unrolling(t: number): Pose {
	const turned = smooth(0, 0.5, t) * (TURNS[4] ?? 0);
	const flat = smooth(0.3, 1, t);
	const gone = 1 - smooth(0.25, 0.7, t);
	const bow = rad(SPAN) * (1 - flat);
	const length = mix(rad(SPAN) * MIDDLE, (LENGTH * (WIDTH - THICK * 2)) / WIDTH, flat);
	const top = mix(-MIDDLE, 0, flat);
	const pieces = MARK.pieces.map((a, i) => {
		const bar = BARS[i] ?? { x: 0, half: 0, colour: a.colour };
		const seat = mix((a.place - 180) / (SPAN / 2), (2 * bar.x - WIDTH) / (WIDTH - THICK * 2), smooth(0.3, 0.95, t));
		const lean = (seat * bow) / 2;
		/* On a circle whose radius grows without end: x and y stay finite through these two quotients. */
		const along = Math.abs(bow) < 1e-6 ? (seat * length) / 2 : (length / bow) * Math.sin(lean);
		const down = Math.abs(bow) < 1e-6 ? 0 : (length / bow) * (1 - Math.cos(lean));
		/* The ring is drawn upright, its opening at the foot, then turned by what is left of the rotation. */
		const rest = rad(turned - (TURNS[4] ?? 0));
		const [x, y] = [along, top + down];
		const half = mix(a.inner, (THICK * SCALE) / 2, flat);
		const reach = (bar.half + THICK / 2) * SCALE;
		return {
			d: outline(CENTRE + x * Math.cos(rest) - y * Math.sin(rest), CENTRE + x * Math.sin(rest) + y * Math.cos(rest), -90 + (lean * 180) / Math.PI + (rest * 180) / Math.PI, {
				from: mix(a.from - MIDDLE, -reach, flat),
				to: mix(a.to - MIDDLE, reach, flat),
				inner: half,
				outer: half,
				round: half,
				bend: [0, 0]
			}),
			fill: css(blend(a.colour, bar.colour, flat))
		};
	});
	const { cap, pointer } = MARK;
	return {
		pieces,
		cap: { radius: cap.radius * gone, fill: css(cap.fill), edge: css(cap.edge), width: cap.width * gone },
		pointer: { from: pointer.from * gone, to: pointer.to * gone, width: pointer.width * gone, angle: REST + turned }
	};
}

/** The drawing at any moment: a whole number is a stop, where it is exactly its file, and what is between is the turn that leads to the next. */
export function pose(moment: number): Pose {
	const step = Math.min(STOPS - 2, Math.max(0, Math.floor(moment)));
	const t = Math.min(1, Math.max(0, moment - step));
	const found = step < STOPS - 2 ? turning(step, t) : unrolling(t);
	found.pieces.forEach((piece, i) => {
		const before = found.pieces.slice(0, i).findLast(({ d }) => d);
		if (before?.d === piece.d) piece.d = '';
	});
	return found;
}
