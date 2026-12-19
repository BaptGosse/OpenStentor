import { translation } from '../types.ts';
import { BRAND } from './brand.ts';
import { CHROME } from './chrome.ts';
import { DOWNLOADS } from './downloads.ts';
import { DOCS } from './docs.ts';
import { FEATURES } from './features.ts';
import { GUIDES } from './guides.ts';
import { COPY, DOWNLOAD } from './home.ts';
import { CREDITS } from './credits.ts';
import { LEGAL } from './legal.ts';
import { LICENCE } from './licence.ts';
import { TOUR } from './tour.ts';
import { TESTS } from './tests.ts';

export default translation({ chrome: CHROME, home: { copy: COPY, download: DOWNLOAD }, downloads: DOWNLOADS, guides: GUIDES, features: FEATURES, tour: TOUR, docs: DOCS, tests: TESTS, brand: BRAND, legal: LEGAL, licence: LICENCE, credits: CREDITS }, []);
