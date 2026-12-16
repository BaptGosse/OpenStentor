import type { Source } from './config.ts';
import type { Publisher } from './legal/publisher.ts';

/**
 * What stops a site from going online: without a public repository to open an issue in, and without an e-mail address,
 * nobody can write to the publisher. The production build refuses to go on until one of them exists.
 */
export function contactProblem(source: Source, publisher: Publisher): string | null {
	if (source.open) return null;
	if (publisher.form === 'named' && publisher.email) return null;
	return 'The legal notice has no means of contact: the source repository is private (SOURCE_PUBLIC is false in src/lib/config.ts) and no e-mail address is given. Fill the `email` field of PUBLISHER in src/lib/legal/publisher.ts, or make the repository public.';
}
