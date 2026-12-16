import { pictures } from '#lib/server/screenshots.ts';
import { parity } from '#lib/server/parity.ts';

export const load = () => ({ ...parity(), views: pictures() });
