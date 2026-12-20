import { expect, test } from 'bun:test';
import { ADVANCED, EXTRAS, extraFile, fileOf, sourceName, THEMES, TOUR, wanted, wantedExtras } from '../src/lib/screens.ts';
import { kept, tour } from '../src/lib/server/tour.ts';

test('the names of the pictures are the ones the integration workflow gives them', () => {
	expect(sourceName('light', 'channels', false)).toBe('light-channels-1280');
	expect(sourceName('dark', 'pads', true)).toBe('dark-pads-1280-adv');
	expect(fileOf('dark', 'pads', true, 960)).toBe('screens/dark-pads-adv-960.webp');
});

test('the tour wants every page in both themes, and advanced mode only where it is chosen', () => {
	const all = wanted();
	expect(all.length).toBe((TOUR.length + ADVANCED.length) * THEMES.length);
	expect(all.filter((entry) => entry.advanced).every((entry) => ADVANCED.includes(entry.page))).toBe(true);
	expect(new Set(all.map((entry) => sourceName(entry.theme, entry.page, entry.advanced))).size).toBe(all.length);
});

test('the extra pictures of a page are named as the integration workflow names them, and each has its words', () => {
	expect(extraFile('light', 'broadcast', 'desk', 960)).toBe('screens/light-broadcast-desk-960.webp');
	const extras = wantedExtras();
	expect(extras.length).toBe(Object.values(EXTRAS).flat().length * THEMES.length);
	expect(extras.map((entry) => entry.source)).toContain('dark-broadcast-network-on');
	expect(extras.map((entry) => entry.source)).toContain('light-broadcast-desk-1280-adv');
});

test('a picture whose files are not there is left out, so that the page still builds', () => {
	expect(kept(undefined)).toBeUndefined();
	expect(kept({ light: { width: 1280, height: 800, files: [{ width: 1280, file: 'screens/nothing-1280.webp' }] } })).toBeUndefined();
	expect(kept({ light: { width: 1280, height: 800, files: [] } })).toBeUndefined();
	expect(typeof tour()).toBe('object');
});
