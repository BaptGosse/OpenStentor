import { existsSync } from 'node:fs';

export const load = () => ({ social: existsSync('static/stills/social-en.jpg') });
