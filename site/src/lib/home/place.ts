/** A moment of the film: a scene, and how far into it, from 0 to 1. */
export interface Place {
	scene: number;
	part: number;
}

/** Where a visitor was on the home page: a moment of the film, or so many pixels after it. */
export type Spot = Place | { past: number };

/** Top and height of a box, from the top of the window. */
export interface Box {
	top: number;
	height: number;
}

/** Where the scenes read best in the film: their words are there, and what they say is being done. */
const READ = 0.34;
const COMPOSED = 0.76;

/**
 * The moment of the film that shows what the visitor is reading among the pictures: the scene that crosses the middle
 * of the window. `null` once they have gone past the last one, where the film would not be seen.
 */
export function reading(scenes: Box[], window: number): Place | null {
	const line = window * 0.45;
	const last = scenes.at(-1);
	if (!last || last.top + last.height < line) return null;
	const scene = Math.max(0, scenes.findLastIndex(({ top }) => top <= line));
	if (scene === scenes.length - 1) return { scene, part: COMPOSED };
	if (scene) return { scene, part: READ };
	/* In the opening: its words, then its console. */
	return { scene, part: (scenes[0]?.top ?? 0) > -window * 0.35 ? 0 : 0.5 };
}

/** The scene whose picture shows best a moment of the film: near its end, the next one is already coming. */
export const pictured = ({ scene, part }: Place, scenes: number): number => Math.min(scenes - 1, part > 0.85 ? scene + 1 : scene);

/** What was kept of a visit, if it can still be read. */
export function parseSpot(value: string | null): Spot | null {
	if (!value) return null;
	try {
		const spot = JSON.parse(value) as Partial<Place & { past: number }> | null;
		if (Number.isFinite(spot?.past)) return { past: Number(spot?.past) };
		if (Number.isInteger(spot?.scene) && Number.isFinite(spot?.part)) return { scene: Number(spot?.scene), part: Number(spot?.part) };
	} catch {
		return null;
	}
	return null;
}
