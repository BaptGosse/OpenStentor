export const SCENES = ['opening', 'voice', 'faders', 'mixes', 'pads', 'record', 'app', 'setup', 'apps', 'everywhere', 'download'] as const;
export type Scene = (typeof SCENES)[number];

/** Heights of the window each scene lasts, with a mouse, then under a thumb: there, one gesture leads to the next scene. */
export const LENGTH: Record<Scene, number> = { opening: 1.7, voice: 2.5, faders: 2.5, mixes: 2.4, pads: 2.6, record: 2.5, app: 4, setup: 2.6, apps: 2.5, everywhere: 2.6, download: 6.4 };
export const SHORT: Record<Scene, number> = { opening: 1.5, voice: 1.7, faders: 1.7, mixes: 1.7, pads: 1.8, record: 1.6, app: 2.9, setup: 1.8, apps: 1.7, everywhere: 1.8, download: 5.4 };
