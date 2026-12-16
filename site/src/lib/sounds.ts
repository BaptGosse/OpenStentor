/** The sounds of the drawn console, made from oscillators and noise. No audio file is involved. */
type Ctx = BaseAudioContext;
type Sound = (ctx: Ctx, out: AudioNode, at: number, seconds: number) => void;

const noises = new WeakMap<Ctx, AudioBuffer>();

function noise(ctx: Ctx): AudioBuffer {
	let buffer = noises.get(ctx);
	if (!buffer) {
		buffer = ctx.createBuffer(1, ctx.sampleRate * 2, ctx.sampleRate);
		const data = buffer.getChannelData(0);
		for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;
		noises.set(ctx, buffer);
	}
	return buffer;
}

interface Shape {
	at: number;
	seconds: number;
	gain: number;
	/** Seconds to reach full level. */
	attack?: number;
	pan?: number;
	/** Keeps the level until the end instead of dying away. */
	hold?: boolean;
}

function shaped(ctx: Ctx, out: AudioNode, { at, seconds, gain, attack = 0.004, pan, hold }: Shape): GainNode {
	const node = ctx.createGain();
	node.gain.setValueAtTime(0, at);
	node.gain.linearRampToValueAtTime(gain, at + attack);
	if (hold) node.gain.setValueAtTime(gain, Math.max(at + attack, at + seconds - 0.04));
	node.gain.exponentialRampToValueAtTime(0.0008, at + seconds);
	if (pan === undefined) node.connect(out);
	else node.connect(new StereoPannerNode(ctx, { pan })).connect(out);
	return node;
}

function tone(ctx: Ctx, out: AudioNode, type: OscillatorType, from: number, shape: Shape, to = from) {
	const node = ctx.createOscillator();
	node.type = type;
	node.frequency.setValueAtTime(from, shape.at);
	if (to !== from) node.frequency.exponentialRampToValueAtTime(to, shape.at + shape.seconds);
	node.connect(shaped(ctx, out, shape));
	node.start(shape.at);
	node.stop(shape.at + shape.seconds + 0.02);
	return node;
}

function hiss(ctx: Ctx, out: AudioNode, type: BiquadFilterType, frequency: number, q: number, shape: Shape) {
	const node = ctx.createBufferSource();
	node.buffer = noise(ctx);
	node.loop = true;
	node.connect(new BiquadFilterNode(ctx, { type, frequency, Q: q })).connect(shaped(ctx, out, shape));
	node.start(shape.at, Math.random());
	node.stop(shape.at + shape.seconds + 0.02);
}

const lowpass = (ctx: Ctx, out: AudioNode, frequency: number, q = 1) => {
	const node = new BiquadFilterNode(ctx, { type: 'lowpass', frequency, Q: q });
	node.connect(out);
	return node;
};

const midi = (note: number) => 440 * 2 ** ((note - 69) / 12);

const kick: Sound = (ctx, out, at) => void tone(ctx, out, 'sine', 150, { at, seconds: 0.28, gain: 0.9 }, 42);

const snare: Sound = (ctx, out, at) => {
	hiss(ctx, out, 'highpass', 1400, 0.7, { at, seconds: 0.17, gain: 0.45 });
	tone(ctx, out, 'triangle', 210, { at, seconds: 0.1, gain: 0.4 }, 140);
};

const hat: Sound = (ctx, out, at) => hiss(ctx, out, 'highpass', 7500, 1, { at, seconds: 0.05, gain: 0.22 });

const crash: Sound = (ctx, out, at) => {
	hiss(ctx, out, 'highpass', 4200, 0.6, { at, seconds: 1.1, gain: 0.4 });
	hiss(ctx, out, 'bandpass', 8200, 3, { at, seconds: 0.8, gain: 0.35 });
};

function chord(ctx: Ctx, out: AudioNode, notes: number[], at: number, seconds: number, gain: number, colour: number) {
	const filter = lowpass(ctx, out, colour, 2);
	for (const note of notes) {
		tone(ctx, filter, 'sawtooth', midi(note) * 1.004, { at, seconds, gain, attack: 0.02, pan: -0.5 });
		tone(ctx, filter, 'sawtooth', midi(note) * 0.996, { at, seconds, gain, attack: 0.02, pan: 0.5 });
	}
}

const bell = (ctx: Ctx, out: AudioNode, note: number, at: number, seconds: number, gain: number) => {
	tone(ctx, out, 'sine', midi(note), { at, seconds, gain });
	tone(ctx, out, 'sine', midi(note) * 2.76, { at, seconds: seconds * 0.4, gain: gain * 0.35 });
};

const SOUNDS: Record<string, Sound> = {
	Applause(ctx, out, at, seconds) {
		for (let i = 0; i < seconds * 85; i++) {
			const t = Math.random() * (seconds - 0.1);
			const swell = Math.min(1, t * 2.5) * Math.min(1, (seconds - t) * 0.8);
			hiss(ctx, out, 'bandpass', 900 + Math.random() * 1900, 1.6, { at: at + t, seconds: 0.03 + Math.random() * 0.03, gain: swell * (0.7 + Math.random() * 1.3), attack: 0.001, pan: Math.random() * 1.6 - 0.8 });
		}
	},
	Laugh(ctx, out, at) {
		[0, 0.2, 0.39, 0.58, 0.78, 1, 1.24, 1.52].forEach((t, i) => {
			const pitch = 300 - i * 15 + (i === 0 ? 30 : 0);
			const seconds = 0.15 + i * 0.012;
			for (const [formant, gain] of [[760, 1.1], [1250, 0.7], [2600, 0.25]] as const) {
				const filter = new BiquadFilterNode(ctx, { type: 'bandpass', frequency: formant, Q: 7 });
				filter.connect(out);
				tone(ctx, filter, 'sawtooth', pitch, { at: at + t, seconds, gain: gain * 2.2, attack: 0.02 }, pitch * 0.82);
			}
			hiss(ctx, out, 'bandpass', 1500, 1, { at: at + t - 0.03 * Number(i > 0), seconds: 0.07, gain: 0.16, attack: 0.02 });
		});
	},
	Intro(ctx, out, at, seconds) {
		const beat = 0.24;
		const chords = [[50, 57, 62, 65], [46, 53, 58, 62], [53, 60, 65, 69], [48, 55, 60, 67]];
		for (let i = 0; i * beat < seconds - 0.3; i++) {
			const t = at + i * beat;
			const notes = chords[Math.floor(i / 6) % 4] ?? [];
			if (i % 2 === 0) kick(ctx, out, t, 0);
			if (i % 4 === 2) snare(ctx, out, t, 0);
			hat(ctx, out, t + beat / 2, 0);
			tone(ctx, lowpass(ctx, out, 500, 3), 'sawtooth', midi((notes[0] ?? 50) - 12), { at: t, seconds: beat * 0.9, gain: 0.35 });
			bell(ctx, out, (notes[i % 4] ?? 62) + 12, t, 0.4, 0.16);
			if (i % 6 === 0) chord(ctx, out, notes, t, beat * 5.6, 0.07, 1800);
		}
	},
	Outro(ctx, out, at, seconds) {
		[[57, 60, 64, 67], [53, 57, 60, 64], [48, 55, 60, 64]].forEach((notes, i) => {
			const t = at + (i * seconds) / 3.4;
			chord(ctx, out, notes, t, i === 2 ? seconds * 0.42 : seconds / 3.2, 0.1, 1300 - i * 200);
			notes.forEach((note, n) => bell(ctx, out, note + 12, t + n * 0.2, 1.2, 0.16));
		});
	},
	Airhorn(ctx, out, at) {
		const filter = new BiquadFilterNode(ctx, { type: 'bandpass', frequency: 1300, Q: 0.6 });
		filter.connect(out);
		for (const [t, seconds] of [[0, 0.16], [0.22, 0.16], [0.44, 1.1]] as const) {
			for (const pitch of [466, 471, 587, 592]) tone(ctx, filter, 'sawtooth', pitch * 1.03, { at: at + t, seconds, gain: 0.26, attack: 0.01, hold: true }, pitch);
		}
	},
	Rimshot(ctx, out, at) {
		tone(ctx, out, 'sine', 190, { at, seconds: 0.2, gain: 0.8 }, 110);
		snare(ctx, out, at, 0);
		tone(ctx, out, 'sine', 130, { at: at + 0.19, seconds: 0.24, gain: 0.9 }, 72);
		kick(ctx, out, at + 0.44, 0);
		crash(ctx, out, at + 0.44, 0);
	},
	Crickets(ctx, out, at, seconds) {
		for (const [pitch, pan, every, start] of [[4300, -0.6, 0.62, 0], [4750, 0.5, 0.83, 0.25], [3900, 0.1, 1.17, 0.5]] as const) {
			for (let t = start; t < seconds - 0.3; t += every) {
				for (let i = 0; i < 4; i++) tone(ctx, out, 'sine', pitch, { at: at + t + i * 0.045, seconds: 0.04, gain: 0.5, attack: 0.012, pan });
			}
		}
	},
	'Drum roll'(ctx, out, at, seconds) {
		const end = seconds - 1;
		for (let t = 0, i = 0; t < end; t += 0.034, i++) {
			const gain = (0.12 + 0.5 * (t / end) ** 1.6) * (i % 2 ? 0.8 : 1);
			hiss(ctx, out, 'bandpass', 2300, 0.6, { at: at + t, seconds: 0.07, gain, attack: 0.002 });
			tone(ctx, out, 'triangle', 190, { at: at + t, seconds: 0.05, gain: gain * 0.5 });
		}
		kick(ctx, out, at + end, 0);
		crash(ctx, out, at + end, 0);
	},
	Jingle(ctx, out, at) {
		[67, 72, 76, 79, 76, 79, 84].forEach((note, i) => bell(ctx, out, note, at + i * 0.17, 1.2, 0.35));
		chord(ctx, out, [60, 64, 67, 72], at + 1.2, 2.4, 0.1, 2400);
	},
	Break(ctx, out, at, seconds) {
		const step = 0.128;
		for (let i = 0; i * step < seconds - 0.2; i++) {
			const s = i % 16;
			const t = at + i * step + (i % 2 ? 0.018 : 0);
			if ([0, 3, 10].includes(s)) kick(ctx, out, t, 0);
			if (s === 4 || s === 12) snare(ctx, out, t, 0);
			hat(ctx, out, t, 0);
			const bass = { 0: 33, 3: 33, 6: 36, 10: 31, 14: 28 }[s];
			if (bass) tone(ctx, lowpass(ctx, out, 700, 6), 'square', midi(bass + 12), { at: t, seconds: 0.24, gain: 0.3 });
		}
	},
	News(ctx, out, at) {
		for (let i = 0; i < 18; i++) if (i % 6 !== 5) bell(ctx, out, i % 3 ? 81 : 86, at + i * 0.11, 0.12, 0.25);
		[0, 0.66, 1.32, 1.98].forEach((t, i) => chord(ctx, out, [[50, 57, 62], [53, 60, 65], [55, 62, 67], [57, 64, 69]][i] ?? [], at + t, i === 3 ? 1.8 : 0.6, 0.16, 2200));
	},
	Guest(ctx, out, at) {
		bell(ctx, out, 76, at, 1.5, 0.6);
		bell(ctx, out, 72, at + 0.55, 2, 0.6);
	},
	Buzzer(ctx, out, at, seconds) {
		for (const pitch of [116, 123, 233]) tone(ctx, lowpass(ctx, out, 1500), 'square', pitch, { at, seconds: seconds - 0.2, gain: 0.2, hold: true });
	},
	Ding: (ctx, out, at) => bell(ctx, out, 88, at, 1, 0.7),
	Rain(ctx, out, at, seconds) {
		hiss(ctx, out, 'lowpass', 1400, 0.3, { at, seconds, gain: 0.8, attack: 0.8 });
		for (let i = 0; i < seconds * 40; i++) hiss(ctx, out, 'bandpass', 2500 + Math.random() * 5000, 8, { at: at + Math.random() * (seconds - 0.1), seconds: 0.02, gain: Math.random() * 0.7, pan: Math.random() * 1.8 - 0.9 });
	},
	Robot(ctx, out, at) {
		const ring = new GainNode(ctx, { gain: 0 });
		ring.connect(out);
		tone(ctx, ring.gain as unknown as AudioNode, 'square', 58, { at, seconds: 2.8, gain: 1, hold: true });
		[190, 240, 160, 310, 205, 205, 140].forEach((pitch, i) => tone(ctx, ring, 'sawtooth', pitch, { at: at + i * 0.34, seconds: 0.28, gain: 0.5, hold: true }, pitch * 1.12));
	}
};

/** Note of each channel key, so that the six of them can be played together. */
const KEYS = [62, 65, 69, 72, 76, 79];

export const playSound = (ctx: Ctx, name: string, out: AudioNode, seconds: number) => SOUNDS[name]?.(ctx, out, ctx.currentTime + 0.005, seconds);

export function playKey(ctx: Ctx, index: number, out: AudioNode) {
	const at = ctx.currentTime + 0.005;
	const note = KEYS[index] ?? 62;
	tone(ctx, lowpass(ctx, out, 2600, 3), 'sawtooth', midi(note - 12), { at, seconds: 0.5, gain: 0.35 });
	bell(ctx, out, note, at, 1.1, 0.5);
}

/** The click of the mechanism under a key. */
export function playClick(ctx: Ctx, out: AudioNode) {
	const at = ctx.currentTime + 0.002;
	hiss(ctx, out, 'bandpass', 2900, 2, { at, seconds: 0.016, gain: 0.5, attack: 0.001 });
	tone(ctx, out, 'sine', 240, { at, seconds: 0.03, gain: 0.25 }, 120);
}
