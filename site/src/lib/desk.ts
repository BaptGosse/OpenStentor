/** The console drawn on the home page: its controls, its colours and the signal in its meters. */
export interface Channel {
	name: string;
	label: string;
	colour: string;
	fader: number;
	listening: boolean;
	muted: boolean;
	level: number;
}

export interface Pad {
	name: string;
	colour: string;
	seconds: number;
}

export type Recorder = 'ready' | 'recording' | 'paused';

const COLOURS = ['#ff4fe0', '#35d94f', '#2f9bea', '#ffc23a', '#4a63f0', '#ff4b46', '#9c6bff', '#25cfe0', '#f2f2f2'];

export const nextColour = (colour: string) => COLOURS[(COLOURS.indexOf(colour) + 1) % COLOURS.length] ?? colour;

const channel = (name: string, label: string, colour: string, fader: number): Channel => ({
	name,
	label,
	colour,
	fader,
	listening: false,
	muted: false,
	level: steady(fader)
});

/** The first six have a fader on the desk; the last three only exist on the display. */
export const channels = (): Channel[] => [
	channel('Microphone 1', '1', '#ff4fe0', 67),
	channel('Microphone 2', '2', '#35d94f', 79),
	channel('Microphone 3', '3', '#2f9bea', 62),
	channel('Bluetooth', '4', '#ffc23a', 37),
	channel('USB', '5', '#4a63f0', 59),
	channel('Pads', '6', '#ff4b46', 70),
	channel('Virtual 1', 'V1', '#6e6e6e', 68),
	channel('Virtual 2', 'V2', '#6e6e6e', 64),
	channel('Virtual 3', 'V3', '#6e6e6e', 57)
];

const bank = (...names: [string, number][]): Pad[] =>
	names.map(([name, seconds], i) => ({
		name,
		seconds,
		colour: ['#f2565a', '#f2e24e', '#45d3ea', '#8f62f0', '#ff9c3d', '#43e062', '#5a5cf2', '#f75fb4'][i] ?? '#fff'
	}));

/** Eight pads a bank, numbered down the left column and then down the right one. */
export const BANKS: Pad[][] = [
	bank(['Applause', 4], ['Laugh', 2.4], ['Intro', 6], ['Outro', 6], ['Airhorn', 1.6], ['Rimshot', 1.2], ['Crickets', 5], ['Drum roll', 3]),
	bank(['Jingle', 5], ['Break', 8], ['News', 4], ['Guest', 3], ['Buzzer', 1.4], ['Ding', 1], ['Rain', 9], ['Robot', 3])
];

export const PADS_CHANNEL = 5;

const gain = (fader: number) => (fader / 100) ** 0.8;

/** Level shown while the signal is stopped. */
export function steady(fader: number): number {
	return 0.7 * gain(fader);
}

/** Level of a channel at `time` seconds: phrases with pauses for voices, steadier for music. */
export function signal(index: number, fader: number, time: number): number {
	const phrase = index < 3 ? Math.min(1, Math.max(0.04, Math.sin(time * 0.55 + index * 2.1) * 2 + 1.1)) : 1;
	const syllable = 0.62 + 0.2 * Math.sin(time * 9.3 + index * 1.7) + 0.16 * Math.sin(time * 17.9 + index * 4.4);
	return Math.min(1, Math.max(0, phrase * syllable * gain(fader)));
}

export function clock(seconds: number): string {
	const whole = Math.floor(seconds);
	return [whole / 3600, (whole / 60) % 60, whole % 60].map((n) => String(Math.floor(n)).padStart(2, '0')).join(':');
}

export const PARTS = ['display', 'strips', 'pads', 'headphones', 'record', 'desk'] as const;
export type Part = (typeof PARTS)[number];

const box = (x: number, y: number, w: number, h: number, r: number) =>
	`M${x + r} ${y}h${w - 2 * r}a${r} ${r} 0 0 1 ${r} ${r}v${h - 2 * r}a${r} ${r} 0 0 1 ${-r} ${r}h${-(w - 2 * r)}a${r} ${r} 0 0 1 ${-r} ${-r}v${-(h - 2 * r)}a${r} ${r} 0 0 1 ${r} ${-r}z`;

/** Outline of each part that the page can point at. The whole desk needs none. */
export const OUTLINES: Record<Exclude<Part, 'desk'>, string> = {
	display: box(320, 82, 775, 455, 28),
	strips: box(200, 546, 996, 854, 18),
	pads: box(1247, 523, 394, 890, 24),
	headphones: box(1112, 102, 560, 196, 24),
	record: box(148, 334, 136, 136, 68)
};

export const BODY =
	'M165 20H1640C1676 22 1712 48 1714 84V1368a75 75 0 0 1-75 75H163a75 75 0 0 1-75-75V84C90 48 126 22 165 20z';

/** The top face, with the recess that holds the display housing. */
export const FACE =
	'M167 90H298a28 28 0 0 1 28 28V505a28 28 0 0 0 28 28H1061a28 28 0 0 0 28-28V116a28 28 0 0 1 28-28H1635a60 60 0 0 1 60 60V1363a60 60 0 0 1-60 60H167a60 60 0 0 1-60-60V150a60 60 0 0 1 60-60z';
