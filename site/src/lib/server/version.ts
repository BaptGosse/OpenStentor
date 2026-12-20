import type { ReleaseState } from './releases.ts';

/** What the application reads to learn whether a newer version is out: the latest published release, nothing else. */
export interface VersionFile {
	version: string | null;
	date: string | null;
}

/** The tag of a release the application can compare: one to four numbers separated by dots. */
const PLAIN = /^\d{1,9}(\.\d{1,9}){0,3}$/;

/** The file for a release, or an empty one while no release is known or its tag is not a plain version. */
export function versionFile(state: ReleaseState): VersionFile {
	if (state.status !== 'released') return { version: null, date: null };
	const { version, date } = state.release;
	const day = date.slice(0, 10);
	if (!PLAIN.test(version) || !/^\d{4}-\d{2}-\d{2}$/.test(day)) return { version: null, date: null };
	return { version, date: day };
}

export function versionResponse(state: ReleaseState): Response {
	return new Response(JSON.stringify(versionFile(state)), { headers: { 'content-type': 'application/json; charset=utf-8' } });
}
