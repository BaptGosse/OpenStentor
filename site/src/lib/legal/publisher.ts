import type { Language } from '../seo.ts';

/** A publisher who shows a name. What is left out is not shown; the postal address and the telephone number become a duty once the site is a professional activity. */
export interface Named {
	form: 'named';
	name: string;
	address?: string;
	telephone?: string;
	email?: string;
}

/** A private person who keeps their name for the host, as article 1-1, II of the French law of 21 June 2004 allows outside a professional activity. */
export interface Anonymous {
	form: 'anonymous';
}

export type Publisher = Named | Anonymous;

/**
 * Who publishes the site: the only place to change it. `{ form: 'anonymous' }` takes the name off the page.
 * `email` is the contact of the project, shown on the legal notice once it is given: the production build asks for it while the source is private.
 */
export const PUBLISHER: Publisher = { form: 'named', name: 'Baptiste Gosselin', email: 'contact@baptgosse.eu' };

/**
 * Whether GitHub holds the full name, home address and telephone number of the publisher, which the
 * same article asks for when they are not on the page. The page says so only once it is true.
 */
export const IDENTITY_HELD_BY_HOST: boolean = true;

/** An address as a link that opens the mail program, and shows the address itself. */
export const mailto = (address: string): string => `[${address}](mailto:${address})`;

/** The company that hosts the site, as its own policies name it. */
export const HOST = {
	name: 'GitHub, Inc.',
	street: '88 Colin P. Kelly Jr. Street, San Francisco, CA 94107',
	country: { en: 'United States', fr: 'États-Unis' } satisfies Record<Language, string>,
	support: 'https://support.github.com',
	privacy: 'https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement',
	abuse: 'https://docs.github.com/communities/maintaining-your-safety-on-github/reporting-abuse-or-spam'
} as const;
