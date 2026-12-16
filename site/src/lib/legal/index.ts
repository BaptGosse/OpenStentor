import { SOURCE, type Source } from '../config.ts';
import type { Language } from '../seo.ts';
import { noticeEn } from './en.ts';
import { noticeFr } from './fr.ts';
import { IDENTITY_HELD_BY_HOST, PUBLISHER, type Publisher } from './publisher.ts';
import type { Notice, Write } from './types.ts';

const WRITE: Record<Language, Write> = { en: noticeEn, fr: noticeFr };

/** Day of the last change of the text. */
export const MODIFIED = '2026-12-16';

export const legalPath = (lang: Language): string => (lang === 'fr' ? '/fr/mentions-legales/' : '/legal/');

export const notice = (lang: Language, publisher: Publisher = PUBLISHER, held: boolean = IDENTITY_HELD_BY_HOST, source: Source = SOURCE): Notice => WRITE[lang](publisher, held, source);
