export const STATES = ['available', 'partial', 'planned', 'out-of-scope', 'console-only'] as const;
export type FeatureState = (typeof STATES)[number];

export interface Feature {
	name: string;
	state: FeatureState;
	/** Works against the simulated console, not confirmed on a real one. */
	simulated: boolean;
	/** Where the official tools offer it and since which firmware, in the words of the language. */
	origin: string;
	notes: string;
}

export interface FeatureGroup {
	title: string;
	id: string;
	features: Feature[];
}
