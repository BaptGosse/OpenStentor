import { Refusal, type Fault } from './fault.ts';
import type { Film } from './film.ts';
import { parseSpot, pictured, reading, type Place, type Spot } from './place.ts';
import { FILM } from './screens.ts';

/** What the projector asks of the page. */
export interface Booth {
	journey: HTMLElement;
	/** Builds the film on a canvas and rehearses it, without showing anything. */
	build(canvas: HTMLCanvasElement, onfail: (fault: Fault) => void): Promise<Film>;
	/** Gives the page the heights of the film, or those of the pictures, at once. */
	lay(live: boolean): void;
	/** Whether another version of the site has been published since this page was loaded. */
	outdated(): Promise<boolean>;
}

/** After this long, in milliseconds, the visitor is reading the pictures: the film comes only where it changes nothing. */
const PATIENCE = 12_000;
/** A film that is ready waits this long, in milliseconds, for the visitor to stop scrolling. Then it comes as they scroll. */
const COURTESY = 400;
/** A film that is not ready after this long is given up, and tried again later. */
const DEADLINE = 25_000;
/** How long to wait before each new try, in milliseconds. After them, the pictures stay. */
const AGAIN = [6_000, 20_000, 60_000];

const sleep = (time: number) => new Promise<void>((done) => setTimeout(done, time));

/** Once the page is there, and has nothing more urgent to do. A picture that never comes does not hold it. */
const leisure = () =>
	new Promise<void>((done) => {
		const soon = () => ('requestIdleCallback' in window ? requestIdleCallback(() => done(), { timeout: 1200 }) : setTimeout(done, 200));
		if (document.readyState === 'complete') return soon();
		const late = setTimeout(soon, 3000);
		addEventListener('load', () => (clearTimeout(late), soon()), { once: true });
	});

/** Once the page is in front of the visitor: a tab opened behind another one draws nothing. */
const seen = () =>
	new Promise<void>((done) => {
		if (!document.hidden) return done();
		const look = () => {
			if (document.hidden) return;
			document.removeEventListener('visibilitychange', look);
			done();
		};
		document.addEventListener('visibilitychange', look);
	});

/** Whether the computer has time: pictures come at the pace of the screen for half a second. */
const free = () =>
	new Promise<boolean>((done) => {
		const start = performance.now();
		let count = 0;
		const beat = () => (++count < 30 ? requestAnimationFrame(beat) : done(performance.now() - start < 30 * 24));
		requestAnimationFrame(beat);
	});

/**
 * Shows the film in the place of the pictures when the machine can draw it, and the pictures again when it cannot.
 * The page is complete without it at every moment: nothing here is waited for, and nothing is said when it fails.
 */
export function projector({ journey, build, lay, outdated }: Booth) {
	const wanted = matchMedia(FILM);
	const ending = new AbortController();
	const { signal } = ending;
	const view = journey.querySelector<HTMLElement>('.view');
	const scenes = [...journey.querySelectorAll<HTMLElement>('section')];
	const opened = performance.now();
	const KEY = `place ${document.documentElement.lang}`;
	let turn = 0;
	let film: Film | undefined;
	let tries = 0;
	let shown = false;
	let refused = false;
	let cramped = false;
	/** Where the visitor comes back to, as long as they have not moved from it. */
	let aim: { place: Place; y: number } | undefined;

	const boxes = () => scenes.map((scene) => scene.getBoundingClientRect());
	const floor = () => journey.getBoundingClientRect().bottom;
	const unseen = () => scrollY < 2 || floor() < 0;

	/** Once the page is at rest, or after a short wait. When it is late, once the film can come without being noticed. */
	const still = (mine: number) =>
		new Promise<void>((done) => {
			const listening = new AbortController();
			const options = { passive: true, signal: listening.signal };
			signal.addEventListener('abort', () => listening.abort(), { once: true });
			let timer: ReturnType<typeof setTimeout>;
			let touched = false;
			const asked = performance.now();
			const enter = () => {
				if (mine !== turn) return listening.abort();
				const late = shown || performance.now() - opened > PATIENCE;
				if (document.hidden || touched || (late && !unseen())) return;
				listening.abort();
				done();
			};
			const settle = () => {
				clearTimeout(timer);
				if (performance.now() - asked > COURTESY) return enter();
				timer = setTimeout(enter, 160);
			};
			addEventListener('scroll', settle, options);
			addEventListener('touchstart', () => (touched = true), options);
			for (const name of ['touchend', 'touchcancel']) addEventListener(name, () => ((touched = false), settle()), options);
			document.addEventListener('visibilitychange', settle, options);
			settle();
		});

	/** Changes the page under the eyes of the visitor: one picture goes as the other comes, and the words slide to their place. */
	const swap = async (change: () => void, scene = 0) => {
		if (!('startViewTransition' in document) || document.hidden) return change();
		const words = scene ? scenes[scene]?.querySelector<HTMLElement>('.words') : null;
		words?.style.setProperty('view-transition-name', 'words');
		const transition = document.startViewTransition(change);
		transition.ready.catch(() => undefined);
		await transition.finished.catch(() => undefined);
		words?.style.removeProperty('view-transition-name');
	};

	/** The pictures, with the scene where the film was, or what comes after the film where it was. */
	const back = (old: Film) => {
		const [place, below] = [old.where(), floor()];
		old.stop();
		lay(false);
		const past = below < innerHeight * 0.45;
		const top = past ? floor() - below : place.scene === 0 && place.part < 0.25 ? -scrollY : (scenes[pictured(place, scenes.length)]?.getBoundingClientRect().top ?? 0);
		scrollBy({ top, behavior: 'instant' });
	};

	const give = (fault: Fault) => {
		console.info('The console is shown as pictures:', fault);
		const old = film;
		turn++;
		film = undefined;
		refused ||= fault === 'refused';
		cramped = fault === 'room';
		if (old) void swap(() => back(old), old.where().scene);
		if (fault === 'slow' || fault === 'lost' || fault === 'missing') void again(fault);
	};

	const again = async (fault: Fault) => {
		const [mine, wait] = [turn, AGAIN[tries++]];
		if (wait === undefined) return;
		await sleep(wait);
		while (mine === turn && !signal.aborted) {
			await seen();
			if (fault !== 'slow' || (await free())) return void start();
			await sleep(10_000);
		}
	};

	/** A file is missing. If the site has been published again, the page is loaded again, once, while nobody reads it yet. */
	const renew = async () => {
		if (scrollY > 2 || performance.now() - opened > PATIENCE || !(await outdated().catch(() => false))) return false;
		try {
			if (sessionStorage.getItem('renewed')) return false;
			sessionStorage.setItem('renewed', 'yes');
		} catch {
			return false;
		}
		location.reload();
		return true;
	};

	const start = async () => {
		const mine = ++turn;
		const { connection } = navigator as Navigator & { connection?: { saveData?: boolean } };
		if (film) {
			const old = film;
			film = undefined;
			void swap(() => back(old), old.where().scene);
		}
		if (!view || refused || !wanted.matches || connection?.saveData || !('WebGL2RenderingContext' in window)) return;
		await leisure();
		await seen();
		if (mine !== turn) return;
		/* A canvas keeps its first context for ever, even a lost one: each try has its own. */
		const canvas = document.createElement('canvas');
		canvas.setAttribute('aria-hidden', 'true');
		view.querySelector('canvas')?.remove();
		view.prepend(canvas);
		const deadline = setTimeout(() => mine === turn && give('slow'), DEADLINE);
		let made: Film;
		try {
			made = await build(canvas, (fault) => mine === turn && give(fault));
		} catch (error) {
			if (mine !== turn) return;
			const fault = error instanceof Refusal ? error.fault : 'refused';
			if (fault === 'missing' && (await renew())) return;
			return give(fault);
		} finally {
			clearTimeout(deadline);
		}
		if (mine !== turn) return made.stop();
		await still(mine);
		if (mine !== turn) return made.stop();
		const place = aim && Math.abs(scrollY - aim.y) < 3 ? aim.place : reading(boxes(), innerHeight);
		await swap(() => {
			if (mine !== turn) return;
			const below = floor();
			lay(true);
			if (!place) scrollBy({ top: floor() - below, behavior: 'instant' });
			if (made.enter(place)) film = made;
			else back(made);
		}, place?.scene);
		if (mine !== turn) return film === made ? undefined : made.stop();
		if (film !== made) return give('room');
		shown = true;
	};

	const keep = () => {
		const below = floor();
		const spot: Spot | null = below < innerHeight * 0.45 ? { past: -below } : (film?.where() ?? reading(boxes(), innerHeight));
		try {
			if (spot) sessionStorage.setItem(KEY, JSON.stringify(spot));
		} catch {
			return;
		}
	};

	/** Brings back a visitor who returns to the page to where they were: the heights of the film and of the pictures differ. */
	const land = () => {
		let spot: Spot | null = null;
		try {
			spot = parseSpot(sessionStorage.getItem(KEY));
		} catch {
			return;
		}
		if (!spot || film) return;
		const scene = 'past' in spot ? undefined : scenes[pictured(spot, scenes.length)];
		const top = 'past' in spot ? floor() + spot.past : spot.scene === 0 && spot.part < 0.25 ? -scrollY : (scene?.getBoundingClientRect().top ?? 0);
		scrollBy({ top, behavior: 'instant' });
		if (!('past' in spot)) aim = { place: spot, y: scrollY };
	};

	let resized: ReturnType<typeof setTimeout>;
	void start();
	wanted.addEventListener('change', () => void start(), { signal });
	addEventListener('pagehide', keep, { signal });
	document.addEventListener('visibilitychange', () => document.hidden && keep(), { signal });
	addEventListener(
		'resize',
		() => {
			clearTimeout(resized);
			resized = setTimeout(() => cramped && ((cramped = false), void start()), 400);
		},
		{ signal }
	);
	return {
		film: () => film,
		keep,
		land,
		stop() {
			turn = -1;
			ending.abort();
			film?.stop();
		}
	};
}
