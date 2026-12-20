import { describe, expect, test } from 'bun:test';
import { parseSpot, pictured, reading } from '../src/lib/home/place.ts';
import { Journey, play } from '../src/lib/studio/journey.ts';
import { bounds, REACH, WHOLE, type Layout, type Room, type Size } from '../src/lib/studio/narrow.ts';
import { Pace } from '../src/lib/studio/pace.ts';
import { CUTS, onAir, SCENES, SWITCHER, type Scene } from '../src/lib/studio/scenes.ts';

const BAR = 52;

/** A page whose words take a part of the window, as measured on the site, from the shortest to the longest. */
const page = ({ w, h }: Size, upright: boolean): Layout => {
	const rooms = Object.fromEntries(
		SCENES.map((scene, i): [Scene, Room] => {
			const top = h * (0.3 + 0.04 * (i % 6));
			return [scene, { left: 0, top, width: w, height: h - top - (upright ? 62 : 0) }];
		})
	);
	return { rooms, upright, edge: upright ? 0.8 : 0.91, unit: (w * 0.92) / 1630 };
};

const SIZES: [number, number][] = [[320, 568], [360, 640], [390, 664], [390, 844], [430, 932], [485, 795], [600, 900], [768, 1024]];

describe('the film of a narrow window', () => {
	test.each(SIZES)('at %i by %i the console is whole between two scenes, under the bar', (w, h) => {
		const size = { w, h };
		const journey = new Journey(size, page(size, true));
		for (let scene = 0; scene < SCENES.length - 1; scene++) {
			for (const p of scene === 0 ? [0.4, 0.5, 0.66, 0.9, 1.06] : scene === SCENES.length - 2 ? [0.86, 0.95] : [SCENES[scene] === 'app' ? 0.92 : 0.86, 1, 1.04]) {
				const { left, top, width, height } = bounds(journey.at(scene + p), size, WHOLE);
				expect(left).toBeGreaterThan(0);
				expect(left + width).toBeLessThan(w);
				expect(top).toBeGreaterThan(BAR);
				expect(top + height).toBeLessThan(h);
			}
		}
	});

	test.each(SIZES)('at %i by %i the ring stays around the console, between the words and the foot', (w, h) => {
		const size = { w, h };
		const { ringTop, ringRadius, ringAlpha } = new Journey(size, page(size, true)).at(0.5);
		const room = page(size, true).rooms.opening;
		expect(ringAlpha).toBeCloseTo(1);
		expect(ringTop + ringRadius * REACH).toBeLessThan(h);
		expect(ringTop - ringRadius * REACH).toBeGreaterThan((room?.top ?? 0) - 40);
	});

	test('the voice comes from beyond the left edge', () => {
		const size = { w: 485, h: 795 };
		const shot = new Journey(size, page(size, true)).at(1.5);
		const far = { x: 297 + shot.comeX * 100, y: 596 + shot.comeZ * 100, lift: shot.comeY * 100 };
		expect(bounds(shot, size, [far]).left).toBeLessThan(0);
		expect(bounds(shot, size, [{ x: 297, y: 596, lift: 12 }]).left).toBeGreaterThan(size.w * 0.2);
	});
});

describe('the film of a wide window', () => {
	/* Read from the film, so that a change made for the narrow windows leaves the wide ones alone. */
	test.each([
		[1440, 900, 0.36, [0.5234, 901, 728, 720, 477, 90, 0]],
		[1440, 900, 2.28, [5.4, 297, 900, 640, 738, 22, 54]],
		[1440, 900, SCENES.indexOf('app') + 0.3, [1.3, 705, 317, 720, 684, 66, 0]]
	] as const)('at %i by %i, position %f', (w, h, at, [zoom, x, y, left, top, elevation, azimuth]) => {
		const shot = new Journey({ w, h }, page({ w, h }, false)).at(at);
		expect(shot.zoom).toBeCloseTo(zoom, 3);
		expect([shot.x, shot.y, shot.left, shot.top, shot.elevation, shot.azimuth].map((v) => Math.round(v * 10) / 10)).toEqual([x, y, left, top, elevation, azimuth]);
	});
});

describe('the pads as a video switcher', () => {
	const obs = SCENES.indexOf('obs');
	const at = (position: number) => {
		const act = { faders: [], press: [], knobs: [], awake: [], lit: [], colours: [] };
		play(act, position);
		return act as { lit: number[]; press: number[]; awake: number[] };
	};

	test('one scene after the other goes on air, and its pad alone is lit', () => {
		for (const [cut, from] of [0.2, ...CUTS].entries()) {
			const { lit } = at(obs + from + 0.02);
			expect(onAir(obs + from + 0.02)).toBe(cut);
			const brightest = lit.indexOf(Math.max(...lit));
			expect(brightest).toBe(SWITCHER[cut] ?? -1);
			expect(Math.max(...lit.filter((_, i) => i !== brightest))).toBeLessThan(0.3);
		}
	});

	test('every pad is lit in the scenes around it', () => {
		for (const position of [obs - 0.5, obs + 0.99, obs + 1.5]) expect(Math.min(...at(position).lit)).toBeGreaterThan(0.9);
	});

	test('a guest has the stage alone, then gives it back', () => {
		const guests = SCENES.indexOf('guests');
		const { awake } = at(guests + 0.4);
		expect(awake[1]).toBeCloseTo(1);
		expect(awake[0]).toBeLessThan(0.3);
		expect(Math.min(...at(guests + 0.98).awake)).toBeGreaterThan(0.95);
	});
});

describe('the place of the visitor', () => {
	const boxes = (scroll: number) => Array.from({ length: 10 }, (_, i) => ({ top: i * 900 - scroll, height: 900 }));

	test('at the top, in the opening, in a scene, at the last one', () => {
		expect(reading(boxes(0), 800)).toEqual({ scene: 0, part: 0 });
		expect(reading(boxes(400), 800)).toEqual({ scene: 0, part: 0.5 });
		expect(reading(boxes(2700), 800)).toMatchObject({ scene: 3 });
		expect(reading(boxes(2400), 800)).toMatchObject({ scene: 3 });
		expect(reading(boxes(8100), 800)).toMatchObject({ scene: 9 });
	});

	test('after the film there is no scene to show', () => {
		expect(reading(boxes(8800), 800)).toBeNull();
		expect(reading([], 800)).toBeNull();
	});

	test('a moment of the film and its picture', () => {
		expect(pictured({ scene: 3, part: 0.4 }, 10)).toBe(3);
		expect(pictured({ scene: 3, part: 0.95 }, 10)).toBe(4);
		expect(pictured({ scene: 9, part: 0.95 }, 10)).toBe(9);
	});

	test('what was kept is read again, anything else is left', () => {
		expect(parseSpot('{"scene":4,"part":0.3}')).toEqual({ scene: 4, part: 0.3 });
		expect(parseSpot('{"past":120}')).toEqual({ past: 120 });
		for (const value of [null, '', 'null', '{', '{"scene":"4"}', '12']) expect(parseSpot(value)).toBeNull();
	});
});

describe('the pace of the pictures', () => {
	const run = (pace: Pace, frame: number, seconds: number) => {
		for (let spent = 0; spent < seconds && !pace.lost; spent += frame) pace.note(frame, Math.min(1, pace.limit));
	};

	test('a quick machine keeps the best resolution', () => {
		const pace = new Pace(1.75);
		run(pace, 1 / 60, 30);
		expect(pace).toMatchObject({ limit: 1.75, lost: false });
	});

	test('a machine busy for a moment goes on, then finds its resolution again', () => {
		const pace = new Pace(1);
		run(pace, 1 / 60, 2);
		run(pace, 0.09, 4);
		expect(pace.lost).toBe(false);
		expect(pace.limit).toBe(0.5);
		run(pace, 1 / 60, 40);
		expect(pace).toMatchObject({ limit: 1, lost: false });
	});

	test('a machine that cannot follow for long stops', () => {
		const pace = new Pace(1);
		run(pace, 0.12, 20);
		expect(pace).toMatchObject({ limit: 0.5, lost: true });
	});

	test('a tab that slept is not a slow machine', () => {
		const pace = new Pace(1);
		for (let i = 0; i < 100; i++) pace.note(4, 1);
		expect(pace).toMatchObject({ limit: 1, lost: false });
	});

	test('before the film, the resolution goes down until the pictures come in time', () => {
		const pace = new Pace(1);
		expect(pace.try(0.01, 1)).toBe(false);
		expect(pace.try(0.04, 1)).toBe(true);
		expect(pace.limit).toBeCloseTo(0.742, 2);
		expect(pace.try(0.2, 0.5)).toBe(false);
		expect(pace.lost).toBe(true);
	});
});
