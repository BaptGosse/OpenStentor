export const SCENES = ['opening', 'voice', 'faders', 'mixes', 'pads', 'obs', 'everywhere', 'guests', 'record', 'app', 'setup', 'apps', 'download'] as const;
export type Scene = (typeof SCENES)[number];

/** Heights of the window each scene lasts, with a mouse, then under a thumb: there, one gesture leads to the next scene. */
export const LENGTH: Record<Scene, number> = { opening: 1.7, voice: 2.5, faders: 2.5, mixes: 2.4, pads: 2.6, obs: 3.4, everywhere: 3, guests: 2.5, record: 2.5, app: 4, setup: 2.6, apps: 2.5, download: 6.4 };
export const SHORT: Record<Scene, number> = { opening: 1.5, voice: 1.7, faders: 1.7, mixes: 1.7, pads: 1.8, obs: 2.4, everywhere: 2.1, guests: 1.7, record: 1.6, app: 2.9, setup: 1.8, apps: 1.7, download: 5.4 };

/** The pads that hold the scenes of OBS, in reading order, and the moments when the next one goes on air. */
export const SWITCHER = [0, 4, 1, 5] as const;
export const CUTS = [0.34, 0.48, 0.62] as const;

/** The scene of OBS on air at a moment of the film: before and after its own scene, the first one. */
export const onAir = (position: number) => {
	const p = position - SCENES.indexOf('obs');
	return p < 0 || p > 0.95 ? 0 : CUTS.filter((at) => p >= at).length;
};
