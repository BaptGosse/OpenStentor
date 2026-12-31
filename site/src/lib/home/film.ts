import { DeskState } from '#lib/desk.svelte.ts';
import { EDGE, END, GESTURES, Journey, levels, openingRing, play, sceneAt, smooth } from '#lib/studio/journey.ts';
import { capY, centre, padX, padY } from '#lib/studio/model.ts';
import type { Layout, Room } from '#lib/studio/narrow.ts';
import { LENGTH, onAir, SCENES, SHORT, type Scene } from '#lib/studio/scenes.ts';
import { Stage } from '#lib/studio/stage.ts';
import { Refusal, type Fault } from './fault.ts';
import type { Place } from './place.ts';
import { BESIDE, HELD, STACKED, TOUCH, UPRIGHT } from './screens.ts';

export interface Parts {
	view: HTMLElement;
	canvas: HTMLCanvasElement;
	/** The window of the application, once it is there: its pictures come after the film. */
	window(): HTMLElement | undefined;
	scenes: HTMLElement[];
	desk: DeskState;
	names: string[];
	/** The mark of the last scene, and what turns its knob. */
	mark: { element: HTMLElement | null; turn(volume: number, time: number): void };
	/** Whether the page is dark: the studio is lit accordingly. */
	night(): boolean;
	/** The film is at its first screen, where the console waits in a narrow window, then under way, then over. */
	onstep(step: Step): void;
	/** The scene of OBS on air, counted from 0. */
	onair: (scene: number) => void;
	/** The film cannot go on: too slow at its lowest quality, its context taken away, or no room left by the words. */
	onfail(fault: Fault): void;
}

export type Step = 'first' | 'film' | 'over';

export interface Film {
	/**
	 * Takes the place of the pictures, once the page has the heights of the film. Without a place, the page does not
	 * scroll. Returns false, and draws nothing, when the words leave no room for it.
	 */
	enter(place: Place | null): boolean;
	where(): Place;
	/** Draws again, after a gesture or a change of light. */
	wake(): void;
	/** Goes to a scene without showing the others: only the moment before it plays. */
	jump(scene: number): void;
	stop(): void;
}

type Corner = { x: number; y: number };

/** The transform that lays a rectangle on four corners, as a CSS matrix. */
function cover(width: number, height: number, [a, b, c, d]: readonly [Corner, Corner, Corner, Corner]): string {
	const [dx1, dx2, dx3] = [b.x - c.x, d.x - c.x, a.x - b.x + c.x - d.x];
	const [dy1, dy2, dy3] = [b.y - c.y, d.y - c.y, a.y - b.y + c.y - d.y];
	const det = dx1 * dy2 - dx2 * dy1;
	const g = (dx3 * dy2 - dx2 * dy3) / det;
	const h = (dx1 * dy3 - dx3 * dy1) / det;
	const m = [
		(b.x - a.x + g * b.x) / width, (b.y - a.y + g * b.y) / width, 0, g / width,
		(d.x - a.x + h * d.x) / height, (d.y - a.y + h * d.y) / height, 0, h / height,
		0, 0, 1, 0,
		a.x, a.y, 0, 1
	];
	return `matrix3d(${m.map((v) => v.toFixed(8)).join()})`;
}

/** Where a jump to the last scene lands: everything is in place. */
const COMPOSED = 0.76;

/** Where the console has covered the words of the opening. */
const COVERED = 0.38;

const mix = (a: number, b: number, t: number) => a + (b - a) * t;

/** Heights kept free for the bar of the site, and for the button at the foot of the window. */
const BAR = 52;
const FOOT = 72;
/** The same for the button alone, in a narrow window. */
const PILL = 62;

/** The window of the application, in its own pixels, and what matters in it: the gain, then the equaliser. */
const APP = { w: 1280, h: 800, gain: { x: 496, y: 436 }, wide: 592, equaliser: { x: 990, y: 400 } };
/** The page of a channel without the menu beside it: what a narrow window shows, whole, on a card. */
const PAGE = { x: 184, w: 1096 };

/** How quickly the film follows a wheel in a narrow window, in radians a second: it is there after half a second. */
const WHEEL = 10;

/** How far from its scene a jump starts, and how long it takes to arrive, in milliseconds. */
const LEAD = 0.14;
const ARRIVAL = 900;

/** The time of the pictures that stand for the film before it starts: it takes over from them. */
const START = 2.4;

/** On a battery, what moves by itself stops after these many seconds without a gesture. The opening and the voice breathe longer. */
const PATIENCE = { living: 25, other: 6 };

/** Ties the console to the scroll. Nothing of it is seen before `enter`. */
export async function film({ view, canvas, window: application, scenes, desk, names, mark, night, onstep, onair, onfail }: Parts): Promise<Film> {
	const touch = matchMedia(TOUCH).matches;
	const listening = new AbortController();
	const { signal } = listening;
	canvas.addEventListener('webglcontextlost', () => onfail('lost'), { signal });
	const stage = await Stage.create(canvas, desk, names, { light: touch, night: night() });
	const end = SCENES.length - 1;
	let journey = new Journey({ w: 1440, h: 900 });
	let rooms: Layout['rooms'] = {};
	let tops: number[] = [];
	let heights: number[] = [];
	let length: Record<Scene, number> = LENGTH;
	/** The words stay in place until they go; and the whole film is composed for a narrow window. */
	let [pinned, upright] = [false, false];
	let size = { w: 1440, h: 900 };
	let place = { x: 0, y: 0, size: 1 };
	let target = 0;
	let position = -1;
	let speed = 0;
	let entered = false;
	let frame = 0;
	let last = 0;
	let time = START;
	let pace = 1;
	let gesture = performance.now();
	let visible = true;
	let stopped = false;
	let step: Step | undefined;
	let air = 0;
	let arrival = { from: 0, start: -ARRIVAL };

	const letters = scenes.map((scene) => [...scene.querySelectorAll<HTMLElement>('.letter')]);
	const frames = scenes.map((scene) => scene.querySelector<HTMLElement>('.frame'));
	const words = scenes.map((scene) => scene.querySelector<HTMLElement>('.words'));
	const pictured = scenes[0]?.querySelector<HTMLElement>('.pictured');
	const met = scenes[0]?.querySelector<HTMLElement>('.met');

	const read = () => {
		const y = scrollY;
		let i = tops.length - 1;
		while (i > 0 && y < (tops[i] ?? 0)) i--;
		target = i + Math.min(1, Math.max(0, y - (tops[i] ?? 0)) / (heights[i] || 1));
	};

	/** The room that the words of each scene leave: under them, or beside them on a phone held sideways. */
	const layout = (): Layout => {
		const beside = matchMedia(BESIDE).matches;
		const stacked = matchMedia(STACKED).matches;
		const foot = upright ? PILL : 0;
		const rooms: Partial<Record<Scene, Room>> = {};
		words.forEach((own, i) => {
			const element = i === 0 && upright ? met : own;
			if (!element) return;
			const [right, bottom] = [element.offsetLeft + element.offsetWidth, element.offsetTop + element.offsetHeight];
			const left = beside && i < end ? right + 12 : 0;
			const top = beside && i < end ? BAR + 10 : bottom + Math.min(28, size.h * 0.025);
			rooms[SCENES[i] as Scene] = { left, top, width: size.w - left, height: Math.max(120, size.h - top - foot) };
		});
		const headline = words[0]?.querySelector('h1')?.getBoundingClientRect();
		const box = frames[0]?.getBoundingClientRect();
		const ring = stacked && headline && box ? { left: headline.left - box.left + headline.width / 2, top: headline.top - box.top + headline.height / 2, radius: headline.width / 2.72 } : openingRing(size);
		const still = frames[0]?.querySelector<HTMLElement>('.console');
		const unit = still?.offsetWidth ? still.offsetWidth / 2100 : undefined;
		return { rooms, ring, beside, upright, ...(still && unit ? { unit, edge: (still.offsetTop + 250 * unit) / size.h } : { edge: EDGE }) };
	};

	/** Whether every scene leaves enough room for what it shows: with very large letters, some may not. */
	const roomy = () =>
		words.every((element, i) => {
			if (!element || i === 0 || i === end) return true;
			const foot = element.offsetTop + element.offsetHeight;
			return matchMedia(BESIDE).matches ? element.offsetTop >= BAR && foot <= size.h : foot < size.h * 0.72;
		});

	const measure = (): boolean => {
		const before = tops.length && scrollY < (tops[end] ?? 0) + (heights[end] ?? 0) ? where() : null;
		/* The picture is as tall as the window without the bars of the browser, the composition as the window with them. */
		size = { w: view.clientWidth, h: frames[0]?.offsetHeight ?? view.clientHeight };
		tops = scenes.map((scene) => scene.getBoundingClientRect().top + scrollY);
		heights = scenes.map((scene, i) => (i === end ? scene.offsetHeight - view.clientHeight : (tops[i + 1] ?? 0) - (tops[i] ?? 0)));
		if (!roomy()) return false;
		pinned = matchMedia(HELD).matches;
		upright = matchMedia(UPRIGHT).matches;
		length = touch ? SHORT : LENGTH;
		stage.lettering = upright ? 1.3 : 1;
		const { element } = mark;
		if (element) place = { x: element.offsetLeft + element.offsetWidth / 2, y: element.offsetTop + element.offsetHeight / 2, size: element.offsetWidth };
		const found = layout();
		rooms = found.rooms;
		journey = new Journey(size, found);
		stage.resize(size.w, view.clientHeight);
		if (before) go(before);
		read();
		wake();
		return true;
	};

	/** The moment that the scroll asks for. */
	const where = (): Place => {
		read();
		const scene = Math.min(end, Math.floor(target));
		return { scene, part: target - scene };
	};
	const go = ({ scene, part }: Place) => {
		const top = (tops[scene] ?? 0) + part * (heights[scene] ?? 0);
		if (Math.abs(top - scrollY) > 1) scrollTo({ top, behavior: 'instant' });
	};

	const speak = (index: number) => {
		const element = words[index];
		if (!element) return;
		const name = SCENES[index] as Scene;
		const p = position - index;
		/* In a wide window with a mouse the words leave with the page. Else the scenes are shorter: they stay in place, then go out. */
		const until = upright ? 0.7 : pinned ? 0.6 : 1 - 1 / length[name];
		const [from, to] = GESTURES[name] ?? [0, 0.16];
		/* In a narrow window the words are there before the camera goes to what they are about. */
		const arrive = index === 0 ? 1 : index === end ? smooth(...END.title, p) : upright ? smooth(0, 0.15, p) : smooth(from, to, p);
		const leave =
			index === 0
				? upright ? 1 - smooth(0.04, 0.17, p) : 1 - smooth(COVERED - 0.02, COVERED, p)
				: name === 'app' && !upright ? 1 - smooth(0.28, 0.35, p) : index === end ? 1 : 1 - smooth(until, until + 0.3 / LENGTH[name], p);
		const shown = p < (index === end ? END.title[0] : -0.001) ? 0 : leave;
		element.style.opacity = shown.toFixed(3);
		element.style.visibility = shown < 0.01 ? 'hidden' : 'visible';
		if (index === 0) {
			canvas.style.pointerEvents = shown < 0.01 ? '' : 'none';
			if (pictured) pictured.style.opacity = (upright ? 1 - smooth(0, 0.1, p) : 1 - smooth(COVERED - 0.06, COVERED, p)).toFixed(3);
			if (met) {
				const said = smooth(0.24, 0.36, p) * (1 - smooth(0.74, 0.84, p));
				met.style.opacity = said.toFixed(3);
				met.style.visibility = said < 0.01 ? 'hidden' : 'visible';
			}
		}
		if (shown < 0.01) return;
		/* The sentence comes first, so that there is time to read it. */
		const text = index === 0 ? 1 : index === end ? smooth(...END.rest, p) : upright ? smooth(0.02, 0.12, p) : smooth(0.1 / length[name], 0.35 / length[name], p);
		element.style.setProperty('--text', text.toFixed(3));
		const list = letters[index] ?? [];
		list.forEach((letter, i) => {
			const start = (i / list.length) * 0.62;
			letter.style.setProperty('--k', smooth(start, start + 0.38, arrive).toFixed(3));
		});
	};

	/** Lays the window of the application between the display and its place in the window. */
	const lay = (app: HTMLElement, out: number, left: number, top: number, width: number) => {
		const height = width / 1.6;
		const goal: Corner[] = [{ x: left, y: top }, { x: left + width, y: top }, { x: left + width, y: top + height }, { x: left, y: top + height }];
		const at = stage.display().map((corner, i) => ({ x: mix(corner.x, goal[i]?.x ?? 0, out), y: mix(corner.y, goal[i]?.y ?? 0, out) })) as unknown as [Corner, Corner, Corner, Corner];
		app.style.opacity = smooth(0, 0.12, out).toFixed(3);
		app.style.transform = cover(app.offsetWidth, app.offsetHeight, at);
	};

	/** In a narrow window: the page of a channel on a card, under the words, simple, then pushed aside by the advanced one. */
	const deal = (app: HTMLElement, p: number) => {
		const out = smooth(0.2, 0.36, p) * (1 - smooth(0.79, 0.92, p));
		app.style.visibility = out > 0.001 ? 'visible' : 'hidden';
		if (out <= 0.001) return;
		const { left, top, width, height } = rooms.app ?? { left: 0, top: BAR, width: size.w, height: size.h - BAR };
		const room = { w: Math.min(width - 2 * Math.max(12, size.w * 0.035), 820), h: height - 16 };
		/* It grows a little all along: a notch of the wheel always moves something. */
		const scale = Math.min(room.w / PAGE.w, room.h / APP.h) * mix(0.92, 1, Math.min(1, Math.max(0, (p - 0.3) / 0.5)));
		const slide = smooth(0.52, 0.66, p) * PAGE.w;
		app.style.clipPath = `inset(0 0 0 ${(PAGE.x * out).toFixed(2)}px round ${(12 + 8 * out).toFixed(1)}px)`;
		const [simple, advanced] = [app.children[0], app.children[1]] as (HTMLElement | undefined)[];
		if (simple) simple.style.transform = `translateX(${(-slide * out).toFixed(2)}px)`;
		if (advanced) {
			advanced.style.opacity = '1';
			advanced.style.visibility = slide > 0 ? 'inherit' : 'hidden';
			advanced.style.clipPath = `inset(0 0 0 ${(PAGE.x * out).toFixed(2)}px)`;
			advanced.style.transform = `translateX(${((PAGE.w - slide) * out).toFixed(2)}px)`;
		}
		lay(app, out, left + (width - PAGE.w * scale) / 2 - PAGE.x * scale, top + (height - APP.h * scale) * 0.4, APP.w * scale);
	};

	/** The window of the application comes out of the display: whole where it can be read, else close to what matters in it. */
	const show = () => {
		const app = application();
		if (!app) return;
		const p = position - SCENES.indexOf('app');
		if (upright) return deal(app, p);
		const out = smooth(0.29, 0.46, p) * (1 - smooth(0.79, 0.92, p));
		app.style.visibility = out > 0.001 ? 'visible' : 'hidden';
		if (out <= 0.001) return;
		const { w, h } = size;
		const free = h - BAR - FOOT - 18;
		const whole = Math.min(w * 0.92, free * 1.6);
		const close = whole < APP.w * 0.7;
		const width = close ? APP.w * Math.min(1, w / APP.wide, Math.max((h - BAR - FOOT - 12) / APP.h, 0.74)) : whole;
		const scale = width / APP.w;
		const height = width / 1.6;
		const [advanced, across] = [smooth(0.6, 0.66, p), smooth(0.58, 0.76, p)];
		const focus = { x: mix(APP.gain.x, APP.equaliser.x, across), y: mix(APP.gain.y, APP.equaliser.y, across) };
		const inside = (middle: number, room: number, long: number) => (long <= room ? (room - long) / 2 : Math.min(0, Math.max(room - long, room / 2 - middle)));
		const top = close ? BAR + 12 + inside(focus.y * scale, h - BAR - FOOT - 12, height) : BAR + 18 + (free - height) / 2;
		app.style.clipPath = '';
		for (const picture of app.children) picture.removeAttribute('style');
		app.style.setProperty('--advanced', advanced.toFixed(3));
		lay(app, out, inside(focus.x * scale, w, width), top, width);
	};

	/** The knob comes up from the foot of the window, turns, then the mark takes its place over the last words. */
	const turn = () => {
		const { element } = mark;
		if (!element) return;
		const p = position - end;
		element.style.visibility = p > 0 ? 'visible' : 'hidden';
		if (p <= 0) return;
		const { w, h } = size;
		const whole = Math.min((h / 3) * (512 / 216), ((w - 32) * 512) / 490, ((h - BAR - 40) * 512) / 490);
		const [up, round, away] = [END.knob, END.turn, END.mark].map(([from, to]) => Math.min(1, Math.max(0, (p - from) / (to - from)))) as [number, number, number];
		const go = away * away * away * (away * (away * 6 - 15) + 10);
		const low = view.clientHeight + whole * 0.24;
		const middle = low + ((BAR + h) / 2 - low) * (1 - (1 - up) ** 3);
		const scale = Math.exp(mix(Math.log(whole / place.size), 0, go));
		element.style.transform = go === 1 ? '' : `translate(${(mix(w / 2, place.x, go) - place.x).toFixed(2)}px, ${(mix(middle, place.y, go) - place.y).toFixed(2)}px) scale(${scale.toFixed(4)})`;
		mark.turn(0.6 * round + 0.4 * smooth(0, 1, round), time);
	};

	/** A wheel moves the page by notches: the film sets off and arrives softly, whatever the browser does between two of them. */
	const follow = (elapsed: number) => {
		const steps = Math.ceil(elapsed * 120);
		for (let i = 0; i < steps; i++) {
			speed += (WHEEL * WHEEL * (target - position) - 2 * WHEEL * speed) * (elapsed / steps);
			position += speed * (elapsed / steps);
		}
	};

	const draw = (now: number) => {
		frame = requestAnimationFrame(draw);
		const gap = (now - last) / 1000;
		const elapsed = Math.min(0.1, gap);
		last = now;
		const before = position;
		const arrived = (now - arrival.start) / ARRIVAL;
		const soft = upright && !touch && arrived >= 1 && position >= 0 && Math.abs(target - position) < 1.5;
		if (soft) follow(elapsed);
		else speed = 0;
		if (arrived < 1) position = target + arrival.from * (1 - Math.max(0, arrived)) ** 3;
		else if (!soft) position = position < 0 || Math.abs(target - position) > 1.5 ? target : position + (target - position) * (1 - Math.exp(-elapsed * 9));
		if (Math.abs(target - position) < 0.00005 && Math.abs(speed) < 0.0005) position = target;
		if (before !== position) gesture = now;

		if (touch) {
			const living = position < 1.8 || desk.sounding || desk.recorder === 'recording';
			const asleep = now - gesture > 1000 * (living ? PATIENCE.living : PATIENCE.other);
			pace = asleep ? Math.max(0, pace - elapsed) : Math.min(1, pace + elapsed * 3);
		}
		const ticked = elapsed * pace * pace * (3 - 2 * pace);
		time += ticked;
		desk.tick(ticked, time, false);
		const shot = journey.at(position);
		if (!touch) {
			shot.azimuth += Math.sin(time * 0.23) * 0.7;
			shot.elevation = Math.min(90, shot.elevation + Math.sin(time * 0.17) * 0.3);
			shot.sweep += Math.sin(time * 0.2) * 9;
		}
		play(stage.act, position, desk.channels.slice(0, 6).map((c) => c.fader));
		const sounding = desk.sounding ? (desk.channels[5]?.level ?? 0) : 0;
		const turned = SCENES[sceneAt(position)] === 'mixes' ? smooth(0.04, 0.5, position % 1) : 1;
		levels(stage.ring.levels, time, 0.25 + 0.75 * turned, sounding * 0.6);
		stage.light(night());
		const drawn = stage.render(shot, elapsed, time);
		show();
		turn();
		if (before !== position) {
			words.forEach((_, i) => speak(i));
			if (air !== (air = onAir(position))) onair(air);
			if (step !== (step = position > end + END.keys[0] ? 'over' : upright && position < 0.3 ? 'first' : 'film')) onstep(step);
		}
		if (drawn && !stage.measure(gap)) return onfail('slow');
		if (pace === 0 && !drawn) {
			cancelAnimationFrame(frame);
			frame = 0;
		}
	};

	const run = () => {
		cancelAnimationFrame(frame);
		frame = 0;
		if (stopped || !entered || !visible || document.hidden) return;
		last = performance.now();
		frame = requestAnimationFrame(draw);
	};

	/** Any gesture sets the film going again. */
	const wake = () => {
		gesture = performance.now();
		if (!frame) run();
	};

	const watcher = new IntersectionObserver(([entry]) => {
		visible = entry?.isIntersecting ?? false;
		run();
	});
	const resizer = new ResizeObserver(() => measure() || onfail('room'));

	/* What the visitor can touch, found from the drawing itself. */
	const near = (x: number, y: number, left: number, top: number, w: number, h: number) => x >= left && x <= left + w && y >= top && y <= top + h;
	const find = (event: PointerEvent) => {
		const box = canvas.getBoundingClientRect();
		const at = stage.pick(event.clientX - box.left, event.clientY - box.top);
		if (!at) return null;
		const { x, y } = at;
		if (Math.hypot(x - 216, y - 402) < 54) return { kind: 'record', index: 0, y } as const;
		for (let i = 0; i < 8; i++) if (near(x, y, padX(i), padY(i), 142, 142)) return { kind: 'pad', index: i, y } as const;
		for (let i = 0; i < 6; i++) {
			const c = centre(i);
			if (near(x, y, c - 34, 562, 68, 68)) return { kind: 'key', index: i, y } as const;
			if (near(x, y, c - 61, 1331, 52, 51)) return { kind: 'listen', index: i, y } as const;
			if (near(x, y, c + 11, 1331, 52, 51)) return { kind: 'mute', index: i, y } as const;
			if (near(x, y, c - 40, capY(desk.channels[i]?.fader ?? 0) - 75, 80, 150)) return { kind: 'fader', index: i, y } as const;
		}
		return null;
	};
	let held: { index: number; offset: number } | null = null;
	let tap: { x: number; y: number; hit: NonNullable<ReturnType<typeof find>> } | null = null;
	const press = ({ kind, index }: NonNullable<ReturnType<typeof find>>) => {
		const pad = desk.pads[index];
		if (kind === 'pad' && pad) desk.play(pad.name, pad.seconds);
		else if (kind === 'key') desk.pressKey(index);
		else if (kind === 'record') desk.record();
		else if (kind === 'listen') desk.toggle(index, 'listening');
		else if (kind === 'mute') desk.toggle(index, 'muted');
		wake();
	};
	const move = (event: PointerEvent) => {
		if (event.pointerType === 'touch') return;
		if (!held) {
			canvas.style.cursor = find(event) ? 'pointer' : '';
			return;
		}
		const box = canvas.getBoundingClientRect();
		const at = stage.pick(event.clientX - box.left, event.clientY - box.top);
		const channel = desk.channels[held.index];
		if (at && channel) channel.fader = Math.min(100, Math.max(0, (1247 - (at.y - held.offset)) / 5.36));
		wake();
	};
	const down = (event: PointerEvent) => {
		const hit = find(event);
		if (!hit) return;
		/* A finger may be starting to scroll: its key is pressed when it leaves, if it has not moved. */
		if (event.pointerType === 'touch') tap = { x: event.clientX, y: event.clientY, hit };
		else if (hit.kind === 'fader') {
			held = { index: hit.index, offset: hit.y - capY(desk.channels[hit.index]?.fader ?? 0) };
			canvas.setPointerCapture(event.pointerId);
		} else press(hit);
	};
	const up = (event: PointerEvent) => {
		held = null;
		if (tap && event.type === 'pointerup' && Math.hypot(event.clientX - tap.x, event.clientY - tap.y) < 10) press(tap.hit);
		tap = null;
	};

	const scrolled = () => {
		read();
		wake();
	};
	addEventListener('scroll', scrolled, { passive: true, signal });
	document.addEventListener('visibilitychange', run, { signal });
	canvas.addEventListener('pointermove', move, { signal });
	canvas.addEventListener('pointerdown', down, { signal });
	canvas.addEventListener('pointerup', up, { signal });
	canvas.addEventListener('pointercancel', up, { signal });

	await stage.ready();
	const window = { w: innerWidth, h: innerHeight };
	const rehearsal = new Journey(window, { rooms: {}, upright: matchMedia(UPRIGHT).matches });
	if (!(await stage.rehearse([0, 1.4, 4.4].map((at) => rehearsal.at(at)), window.w, window.h))) {
		stage.dispose();
		listening.abort();
		throw new Refusal('slow');
	}

	return {
		enter(to) {
			if (!measure()) return false;
			entered = true;
			if (to) go(to);
			read();
			position = -1;
			draw(performance.now());
			resizer.observe(view);
			for (const element of words) if (element) resizer.observe(element);
			watcher.observe(view);
			return true;
		},
		where,
		wake,
		jump(scene) {
			arrival = { from: scene ? -LEAD : LEAD, start: performance.now() + 60 };
			scrollTo({ top: (tops[scene] ?? 0) + (scene === end ? COMPOSED * (heights[scene] ?? 0) : 0), behavior: 'instant' });
			scrolled();
		},
		stop() {
			stopped = true;
			cancelAnimationFrame(frame);
			listening.abort();
			watcher.disconnect();
			resizer.disconnect();
			for (const element of [...words, pictured, met, mark.element, ...letters.flat()]) element?.removeAttribute('style');
			mark.turn(1, 0);
			stage.dispose();
		}
	};
}
