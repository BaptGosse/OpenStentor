import type { Source } from './config.ts';
import { PUBLISHER, type Publisher } from './legal/publisher.ts';

/** Who wrote the pages, as structured data: the name the legal notice shows, and nothing else about them. */
export function author(publisher: Publisher = PUBLISHER): { '@type': 'Person'; name: string } | undefined {
	return publisher.form === 'named' ? { '@type': 'Person', name: publisher.name } : undefined;
}

/** The pages that speak of the same application: the repository, once anyone can read it. */
export const sameAs = (source: Source): { sameAs: string[] } | Record<string, never> => (source.url ? { sameAs: [source.url] } : {});
