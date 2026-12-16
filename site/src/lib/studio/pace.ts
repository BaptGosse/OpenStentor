/** Seconds for one picture: what is aimed at, what fewer pixels must improve, what is no film any more. */
export const PACE = { good: 0.022, late: 1 / 24, stuck: 1 / 14 };
/** The lowest resolution, in pixels of the canvas for one of the page. */
export const LOWEST = 0.5;
/** Seconds of bad pictures at the lowest resolution before the film gives up: a computer may only be busy for a moment. */
const PATIENCE = 5;
/** Seconds of easy pictures before the resolution goes up again. */
const EASE = 8;

/**
 * Finds the resolution at which the pictures come in time. It goes down while that helps, and up again, twice at most,
 * once they have come easily for a while.
 */
export class Pace {
	/** The highest resolution to draw at. */
	limit: number;
	/** The device has not been able to follow for several seconds, at the lowest resolution. */
	lost = false;
	readonly #best: number;
	#frames = -20;
	#spent = 0;
	#before = Infinity;
	#stuck = 0;
	#easy = 0;
	#raises = 2;

	constructor(best: number) {
		this.limit = this.#best = best;
	}

	/** Takes note of a picture that took `elapsed` seconds, drawn at `ratio`. Returns whether the limit has changed. */
	note(elapsed: number, ratio: number): boolean {
		if (elapsed > 1 || ++this.#frames <= 0) return false;
		this.#spent += elapsed;
		if (this.#spent < 0.6 || this.#frames < 5) return false;
		const [mean, spent, limit] = [this.#spent / this.#frames, this.#spent, this.limit];
		this.#frames = this.#spent = 0;
		this.#stuck = mean > PACE.stuck ? this.#stuck + spent : 0;
		this.#easy = mean < PACE.good ? this.#easy + spent : 0;
		if (mean < PACE.good) {
			this.#before = Infinity;
			if (this.#easy > EASE && this.#raises > 0 && limit < this.#best) {
				this.#raises--;
				this.#easy = 0;
				this.limit = Math.min(this.#best, limit / 0.7);
			}
		} else if (ratio > LOWEST && (mean > PACE.late || mean < this.#before * 0.92)) {
			this.#before = mean;
			this.#stuck = 0;
			this.limit = Math.max(LOWEST, ratio * (mean > PACE.stuck ? 0.6 : 0.78));
		}
		this.lost = this.#stuck >= PATIENCE;
		return this.limit !== limit;
	}

	/** Takes note of the shortest of several pictures drawn before the film. Returns whether it is worth trying again, lower. */
	try(shortest: number, ratio: number): boolean {
		if (shortest < PACE.good) return false;
		this.lost = ratio <= LOWEST && shortest >= PACE.stuck;
		if (ratio <= LOWEST) return false;
		this.limit = Math.max(LOWEST, ratio * Math.max(0.5, Math.min(0.85, Math.sqrt(PACE.good / shortest))));
		return true;
	}
}
