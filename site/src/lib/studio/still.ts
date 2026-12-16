import type { Lang } from '#lib/home/copy.ts';
import { NAME } from '#lib/brand.ts';
import { DeskState } from '#lib/desk.svelte.ts';
import { levels, play } from './journey.ts';
import { KNOBS } from './model.ts';
import { DISPLAY, fill, RECORD, STRIPS, VOICE, WHOLE, type Point } from './narrow.ts';
import { SCENES, type Scene } from './scenes.ts';
import { STILL, type Shot } from './shot.ts';
import { Stage } from './stage.ts';

type Pictured = Exclude<Scene, 'opening' | 'app'>;

interface View {
	/** The moment of the scene, which says where the faders, the pads and the knobs are. */
	moment: number;
	shot: Partial<Shot>;
	/** How many units of the drawing go across a wide picture, where the whole console stands. */
	wide: number;
	/** What a narrow picture holds from side to side: the edges of the window may cut the rest, never its top or its foot. */
	narrow: { holds: Point[]; shot?: Partial<Shot> };
}

const VIEWS: Record<Pictured, View> = {
	voice: {
		moment: 0.45,
		wide: 2750,
		narrow: { holds: VOICE, shot: { azimuth: -20, comeX: -9, comeY: 1.2, comeZ: 5, comeLoud: 1 } },
		shot: { x: 700, elevation: 32, azimuth: -14, lens: 14, sound: 1 }
	},
	faders: { moment: 0.5, wide: 2350, narrow: { holds: WHOLE, shot: { elevation: 42, azimuth: 24 } }, shot: { elevation: 31, azimuth: 30, sweep: 10 } },
	mixes: {
		moment: 0.5,
		wide: 2350,
		narrow: { holds: WHOLE, shot: { elevation: 44, azimuth: -18, ringAround: 92 } },
		shot: { elevation: 36, azimuth: -22, ringX: KNOBS[2]?.x ?? 0, ringY: 223, ringLift: 1.5, ringLaid: 1, ringLines: 0, ringAround: 76, ringAlpha: 1 }
	},
	pads: { moment: 0.36, wide: 2350, narrow: { holds: WHOLE, shot: { elevation: 46, azimuth: 16 } }, shot: { elevation: 34, azimuth: 24, studio: 0.6, pads: 0.72, sweep: 40 } },
	record: { moment: 0.4, wide: 2350, narrow: { holds: RECORD, shot: { x: 400, y: 380, lens: 22, azimuth: -38, elevation: 34 } }, shot: { elevation: 28, azimuth: -30, sweep: 0 } },
	setup: { moment: 0.75, wide: 2300, narrow: { holds: WHOLE }, shot: { elevation: 46, azimuth: -12 } },
	apps: { moment: 0.45, wide: 2250, narrow: { holds: [...DISPLAY, ...STRIPS] }, shot: { elevation: 38, azimuth: 12, names: 1, sweep: 10 } },
	download: { moment: 0.8, wide: 2200, narrow: { holds: WHOLE }, shot: { elevation: 32, azimuth: 0 } }
};

/** The pictures serve both languages: these names are the same in English and in French. */
const NAMES = ['Solo', 'Duo', 'Web', 'Chat', 'Arcade', 'Radio'];

async function draw(width: number, height: number, shot: Shot, at: number, ringOnly = false): Promise<HTMLCanvasElement> {
	await Promise.all([400, 500, 600].map((weight) => document.fonts.load(`${weight} 20px 'Radio Canada Variable'`)));
	const canvas = document.createElement('canvas');
	const desk = new DeskState();
	const stage = await Stage.create(canvas, desk, NAMES, { maxRatio: 1, anyMachine: true });
	if (at >= SCENES.indexOf('record') && at < SCENES.indexOf('app')) Object.assign(desk, { recorder: 'recording', recorded: 754 });
	if (ringOnly) stage.hideConsole();
	stage.lettering = width < 1200 ? 1.3 : 1;
	stage.resize(width, height, 1);
	play(stage.act, at);
	levels(stage.ring.levels, 2.4, 1, 0);
	stage.render(shot, 1, 2.4, true);
	const out = document.createElement('canvas');
	out.width = width;
	out.height = height;
	out.getContext('2d')?.drawImage(canvas, 0, 0);
	stage.dispose();
	return out;
}

/** Takes away the empty rows above and under what is drawn. A picture that touches them would look cut: it is refused. */
function trim(canvas: HTMLCanvasElement): HTMLCanvasElement {
	const { width, height } = canvas;
	const data = canvas.getContext('2d')?.getImageData(0, 0, width, height).data ?? new Uint8ClampedArray();
	const empty = (y: number) => {
		for (let x = 0; x < width; x++) if ((data[(y * width + x) * 4 + 3] ?? 0) > 1) return false;
		return true;
	};
	let [top, foot] = [0, height - 1];
	while (top < foot && empty(top)) top++;
	while (foot > top && empty(foot)) foot--;
	if (top === 0 || foot === height - 1) throw new Error('The picture is cut at its top or at its foot.');
	const out = document.createElement('canvas');
	out.width = width;
	out.height = foot - top + 1;
	out.getContext('2d')?.drawImage(canvas, 0, -top);
	return out;
}

const webp = (canvas: HTMLCanvasElement, quality = 0.82) => canvas.toDataURL('image/webp', quality);

/** Draws a scene as a picture, without its ground. */
export async function still(scene: Pictured, narrow = false): Promise<string> {
	const { moment, wide, narrow: close, shot } = VIEWS[scene];
	const width = narrow ? 1080 : 1800;
	const height = 2400;
	const pose: Shot = { ...STILL, lens: 16, ...shot, zoom: width / wide, left: width / 2, top: height / 2 };
	if (narrow) {
		Object.assign(pose, close.shot);
		const { zoom, left, top } = fill(pose, close.holds, { left: width * 0.04, top: 0, width: width * 0.92, height }, { w: width, h: height }, [0.5, 0.3]);
		Object.assign(pose, { zoom, left, top });
	}
	return webp(trim(await draw(width, height, pose, SCENES.indexOf(scene) + moment)));
}

/** The console of the opening, seen from above: 2100 units of the drawing across, its rear edge 250 under the top. */
export async function rear(width: number): Promise<string> {
	const zoom = width / 2100;
	const height = Math.round(1880 * zoom);
	return webp(await draw(width, height, { ...STILL, y: 20, zoom, left: width / 2, top: 250 * zoom }, 0));
}

/** The ring of the opening, in a square of 3.4 radii, with or without the circles around the headline. */
export async function ring(lines: 0 | 1): Promise<string> {
	const size = 900;
	const shot = { ...STILL, left: size / 2, top: size / 2, ringLeft: size / 2, ringTop: size / 2, ringRadius: size / 3.4, ringLines: lines, ringAlpha: 1 };
	return webp(await draw(size, size, shot, 0, true), 0.8);
}

/** The picture shown with a link to the site: the mark, the name, and the console rising from the edge. */
export async function social(lang: Lang): Promise<string> {
	const scene = new Image();
	scene.src = await still('setup');
	const mark = new Image();
	mark.src = '/icon.svg';
	await Promise.all([scene.decode(), mark.decode(), document.fonts.load("700 20px 'Radio Canada Variable'")]);
	const out = document.createElement('canvas');
	out.width = 1200;
	out.height = 630;
	const c = out.getContext('2d');
	if (!c) return '';
	c.fillStyle = '#f5f5f7';
	c.fillRect(0, 0, 1200, 630);
	const width = 1180;
	c.drawImage(scene, (1200 - width) / 2, 190, width, (width * scene.height) / scene.width);
	c.font = "700 84px 'Radio Canada Variable'";
	c.letterSpacing = '-2px';
	const left = (1200 - c.measureText(NAME).width - 116) / 2;
	c.drawImage(mark, left, 52, 92, 92);
	c.fillStyle = '#17171b';
	c.fillText(NAME, left + 116, 127);
	c.letterSpacing = '0px';
	c.font = "400 32px 'Radio Canada Variable'";
	c.textAlign = 'center';
	c.fillStyle = '#6e6e73';
	c.fillText(lang === 'fr' ? 'Pour la RØDECaster Pro II de RØDE. Projet indépendant.' : 'For the RØDECaster Pro II by RØDE. Independent project.', 600, 196);
	return out.toDataURL('image/jpeg', 0.9);
}
