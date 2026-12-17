import { language, type Code } from '#lib/lang/languages.ts';

/** Sets a text right for its language: spaces that do not break, quotes, punctuation. */
export const typo = (text: string, code: Code): string => language(code).typo(text);
