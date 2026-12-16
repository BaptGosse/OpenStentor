import { NAME } from './brand.ts';

/** The only place that names the repository and the address of the site. */
export const REPOSITORY = `BaptGosse/${NAME}`;
export const REPOSITORY_URL = `https://github.com/${REPOSITORY}`;
export const RELEASES_API = `https://api.github.com/repos/${REPOSITORY}/releases/latest`;
export const SITE_URL = `https://baptgosse.github.io/${NAME}`;

export const fileUrl = (path: string) => `${REPOSITORY_URL}/blob/main/${path}`;
export const commitUrl = (commit: string) => `${REPOSITORY_URL}/commit/${commit}`;
export const issueUrl = (number: string) => `${REPOSITORY_URL}/issues/${Number(number)}`;
