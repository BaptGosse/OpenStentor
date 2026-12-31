import { clock, type Channel, type Recorder } from '#lib/desk.ts';
import { COLOURS } from './colours.ts';

export const FONT = "'Radio Canada Variable', 'Radio Canada', system-ui, sans-serif";

export interface Picture {
	channels: Channel[];
	/** Names of the first channels. */
	names: string[];
	recorder: Recorder;
	recorded: number;
	/** Length of each bar of the ring, from 0 to 1. */
	levels: ArrayLike<number>;
}

export function sheet(width: number, height: number): CanvasRenderingContext2D {
	const canvas = document.createElement('canvas');
	canvas.width = width;
	canvas.height = height;
	const context = canvas.getContext('2d');
	if (!context) throw new Error('This browser cannot draw on a canvas.');
	return context;
}

export const lampOf = (recorder: Recorder) => ({ ready: '#f02a1e', recording: '#ff2a1f', paused: '#ff9012' })[recorder];

export const GLASS = { x: 355, y: 131, w: 704, h: 371 };

/** Bars of the mark: where they start, how they turn, from the opening at the upper right. */
const STEP = 0.4333;
const FIRST = -0.2452;

/** The picture of the display: the ring of sound, the time and the level line of the project. */
export function drawDisplay(c: CanvasRenderingContext2D, scale: number, { channels, names, recorder, recorded, levels }: Picture) {
	c.setTransform(scale, 0, 0, scale, -GLASS.x * scale, -GLASS.y * scale);
	c.fillStyle = '#000';
	c.fillRect(GLASS.x, GLASS.y, GLASS.w, GLASS.h);

	const [x, y] = [504, 316];
	c.lineCap = 'round';
	c.lineWidth = 12;
	COLOURS.forEach((colour, i) => {
		const turn = FIRST + i * STEP;
		const [from, to] = [66, 70 + 58 * (levels[i] ?? 0)];
		c.strokeStyle = colour;
		c.beginPath();
		c.moveTo(x + Math.cos(turn) * from, y + Math.sin(turn) * from);
		c.lineTo(x + Math.cos(turn) * to, y + Math.sin(turn) * to);
		c.stroke();
	});
	c.fillStyle = '#2a2a30';
	c.beginPath();
	c.arc(x, y, 46, 0, Math.PI * 2);
	c.fill();
	c.strokeStyle = '#fff';
	c.beginPath();
	c.moveTo(x + 12, y - 12);
	c.lineTo(x + 24, y - 24);
	c.stroke();

	c.fillStyle = '#f5f5f7';
	c.font = `600 84px ${FONT}`;
	c.textAlign = 'left';
	c.fillText(clock(recorded), 668, 262);
	if (recorder !== 'ready') {
		c.fillStyle = lampOf(recorder);
		c.beginPath();
		c.arc(1022, 182, 8, 0, Math.PI * 2);
		c.fill();
	}

	const bars = 39;
	c.lineWidth = 5;
	for (let i = 0; i < bars; i++) {
		const channel = channels[Math.floor((i / bars) * 6)];
		const shape = 0.45 + 0.55 * Math.abs(Math.sin(i * 1.9 + (levels[i % 13] ?? 0) * 2));
		const half = 2 + 46 * (channel?.level ?? 0) * shape;
		c.strokeStyle = COLOURS[Math.floor(i / 3)] ?? '#fff';
		c.beginPath();
		c.moveTo(672 + i * 9.4, 332 - half);
		c.lineTo(672 + i * 9.4, 332 + half);
		c.stroke();
	}
	c.lineCap = 'butt';

	c.font = `500 23px ${FONT}`;
	names.slice(0, 3).forEach((name, i) => {
		const left = 668 + i * 128;
		c.fillStyle = channels[i]?.colour ?? '#fff';
		c.beginPath();
		c.roundRect(left, 420, 17, 17, 5);
		c.fill();
		c.fillStyle = '#c9c9d0';
		c.fillText(name, left + 26, 437);
	});
}

/** A silicone key lit from below: deeper in the middle, paler on its edge. */
export function keyLight(pad: boolean): HTMLCanvasElement {
	const c = sheet(128, 128);
	c.fillStyle = pad ? '#c4c4c4' : '#b4b4b4';
	c.fillRect(0, 0, 128, 128);
	const glow = c.createRadialGradient(64, 64, 0, 64, 64, 92);
	if (pad) {
		glow.addColorStop(0, '#d2d2d2');
		glow.addColorStop(0.6, '#ebebeb');
		glow.addColorStop(1, '#ffffff');
	} else {
		glow.addColorStop(0, '#ffffff');
		glow.addColorStop(0.75, '#dedede');
		glow.addColorStop(1, '#d4d4d4');
	}
	c.fillStyle = glow;
	c.fillRect(0, 0, 128, 128);
	return c.canvas;
}

export type Icon = 'listen' | 'mute' | 'previous' | 'next';

/** A key with a black drawing on it. The light only comes out around the drawing. */
export function iconKey(icon: Icon): HTMLCanvasElement {
	const c = sheet(256, 256);
	const wide = icon === 'previous' || icon === 'next';
	c.fillStyle = '#d4d4d4';
	c.fillRect(0, 0, 256, 256);
	c.translate(128, 128);
	c.scale(256 / (wide ? 88 : 52), 256 / 51);
	c.strokeStyle = c.fillStyle = '#040404';
	c.lineWidth = wide ? 3.5 : 3;
	c.lineCap = c.lineJoin = 'round';
	if (icon === 'listen') c.stroke(new Path2D('M-7 2C-11-12 8-15 10-4 11 3 4 4 3 9 1 14-5 13-5 8M-2 0C-3-7 5-8 5-3 5 0 2 1 0 3M-13-6v9M-18-3v4'));
	else if (icon === 'mute') {
		const speaker = new Path2D('M-11-4h6l8-7v22l-8-7h-6zM-12-12L13 11');
		c.fill(speaker);
		c.stroke(speaker);
	} else c.stroke(new Path2D(icon === 'previous' ? 'M5-10.500l-11 10.500 11 10.500' : 'M-5-10.500l11 10.500-11 10.500'));
	return c.canvas;
}

export const RECORD_SIZE = 100;

export function recordLight(): HTMLCanvasElement {
	const c = sheet(512, 512);
	c.scale(5.12, 5.12);
	c.fillStyle = '#fff';
	c.fillRect(0, 0, 100, 100);
	const glow = c.createRadialGradient(50, 50, 26, 50, 50, 50);
	glow.addColorStop(0, '#d8d8d8');
	glow.addColorStop(0.55, '#ffffff');
	glow.addColorStop(1, '#c9c9c9');
	c.fillStyle = glow;
	c.fillRect(0, 0, 100, 100);
	c.fillStyle = '#020202';
	c.beginPath();
	c.arc(50, 50, 27, 0, Math.PI * 2);
	c.fill();
	c.font = `600 22px ${FONT}`;
	c.textAlign = 'center';
	c.fillStyle = '#fff';
	c.fillText('REC', 50, 57.8);
	return c.canvas;
}

/** White lettering printed on the top, on a transparent sheet in the coordinates of the drawing. */
export function lettering(scale: number): { canvas: HTMLCanvasElement; x: number; y: number; w: number; h: number }[] {
	const areas = [
		{
			x: 1160,
			y: 110,
			w: 460,
			h: 40,
			draw: (c: CanvasRenderingContext2D) => {
				[1184, 1321, 1459, 1597].forEach((x, i) => print(c, String(i + 1), x, 139, 24, 600, 'center'));
				c.lineWidth = 2.5;
				c.strokeStyle = '#fff';
				c.stroke(new Path2D('M1381 139v-7a10 10 0 0 1 20 0v7'));
				c.fillStyle = '#fff';
				c.fillRect(1379, 131, 5, 11);
				c.fillRect(1398, 131, 5, 11);
			}
		}
	];
	return areas.map(({ draw, ...area }) => {
		const c = sheet(area.w * scale, area.h * scale);
		c.setTransform(scale, 0, 0, scale, -area.x * scale, -area.y * scale);
		draw(c);
		return { canvas: c.canvas, ...area };
	});
}

export function nameplate(label: string): HTMLCanvasElement {
	const c = sheet(640, 160);
	c.scale(4, 4);
	print(c, label, 80, 26, 23, 600, 'center');
	return c.canvas;
}

function print(c: CanvasRenderingContext2D, value: string, x: number, y: number, size: number, weight: number, align: CanvasTextAlign = 'left') {
	c.font = `${weight} ${size}px ${FONT}`;
	c.textAlign = align;
	c.fillStyle = '#fff';
	c.fillText(value, x, y);
}

/** The shadow of the console on the table, blurred once. */
export function groundShadow(): HTMLCanvasElement {
	const c = sheet(512, 512);
	c.filter = 'blur(26px)';
	c.fillStyle = 'rgba(0,0,0,.5)';
	c.beginPath();
	c.roundRect(96, 108, 320, 300, 20);
	c.fill();
	c.filter = 'blur(7px)';
	c.fillStyle = 'rgba(0,0,0,.75)';
	c.beginPath();
	c.roundRect(98, 112, 316, 290, 16);
	c.fill();
	return c.canvas;
}

/** Fine grain of the painted metal. */
export function grain(): HTMLCanvasElement {
	const c = sheet(256, 256);
	const image = c.createImageData(256, 256);
	for (let i = 0; i < image.data.length; i += 4) {
		const v = 118 + Math.random() * 20;
		image.data[i] = image.data[i + 1] = image.data[i + 2] = v;
		image.data[i + 3] = 255;
	}
	c.putImageData(image, 0, 0);
	return c.canvas;
}
