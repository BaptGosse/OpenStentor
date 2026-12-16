export const STATES = ['available', 'partial', 'planned', 'out-of-scope', 'console-only'] as const;
export type FeatureState = (typeof STATES)[number];

export const STATE_LABELS: Record<FeatureState, string> = {
	available: 'Available',
	partial: 'Partial',
	planned: 'Planned',
	'out-of-scope': 'Out of scope',
	'console-only': 'Console only'
};

export interface Feature {
	name: string;
	state: FeatureState;
	/** Works against the simulated console, not confirmed on a real one. */
	simulated: boolean;
	where: string;
	since: string;
	notes: string;
}

export interface FeatureGroup {
	title: string;
	id: string;
	features: Feature[];
}
