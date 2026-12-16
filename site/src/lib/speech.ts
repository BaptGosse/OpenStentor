export const smooth = (from: number, to: number, x: number) => {
	const t = Math.min(1, Math.max(0, (x - from) / (to - from)));
	return t * t * (3 - 2 * t);
};

/** One around 0, nothing from 1 on either side. */
export const bump = (x: number) => (Math.abs(x) < 1 ? (1 - x * x) ** 2 : 0);

const RATE = 60;
/** Sentences: for each, its syllables with their strength from 1 to 9, spaces between words, then the silence in seconds. */
const SENTENCES: [string, number][] = [
	['5 38 4 296 35 2', 1.1],
	['47 3 82 54', 0.9],
	['3 69 2 47 385 3 42', 1.5],
	['8 35 2 73', 1.2],
	['4 26 93 4 58 3 2', 1.7]
];

/** The energy of the voice along time, sampled once. */
const ENERGY = (() => {
	const beats: { at: number; force: number; width: number }[] = [];
	let time = 0.35;
	for (const [sentence, silence] of SENTENCES) {
		const start = time;
		for (const mark of sentence) {
			if (mark === ' ') {
				time += 0.07;
				continue;
			}
			const force = Number(mark) / 9;
			const width = 0.1 + 0.07 * force;
			beats.push({ at: time + width, force, width });
			time += 0.12 + 0.11 * force;
		}
		/* The voice goes down at the end of a sentence. */
		for (const beat of beats) if (beat.at > start) beat.force *= 1 - 0.35 * smooth(0.55, 1, (beat.at - start) / (time - start));
		time += silence;
	}
	const samples = new Float32Array(Math.ceil(time * RATE));
	samples.forEach((_, i) => {
		let voiced = 0;
		let open = 0;
		for (const { at, force, width } of beats) {
			const x = (i / RATE - at) / width;
			voiced += force * bump(x * 0.62);
			open = Math.max(open, bump(x * 0.4));
		}
		samples[i] = 0.175 * voiced - 0.05 * open;
	});
	return samples;
})();

/** What the voice adds to the height of the drawing, `time` seconds after it has started. */
export function speech(time: number): number {
	if (time <= 0) return 0;
	const at = (time * RATE) % ENERGY.length;
	const i = Math.floor(at);
	const [from = 0, to = 0] = [ENERGY[i], ENERGY[(i + 1) % ENERGY.length]];
	return from + (to - from) * (at - i);
}
