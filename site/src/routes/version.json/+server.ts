import { latestRelease } from '#lib/server/releases.ts';
import { versionResponse } from '#lib/server/version.ts';

export const prerender = true;

export const GET = async () => versionResponse(await latestRelease());
