import { prefix, type Code } from './languages.ts';

/** Addresses of the pages, without the base path of a preview. Only the guides and the legal notice have a slug of their own in each language. */
export const homePath = (code: Code): string => `${prefix(code)}/`;
export const featuresPath = (code: Code): string => `${prefix(code)}/features/`;
export const tourPath = (code: Code): string => `${prefix(code)}/tour/`;
export const downloadsPath = (code: Code): string => `${prefix(code)}/downloads/`;
export const guidesPath = (code: Code): string => `${prefix(code)}/guides/`;
export const guidePath = (code: Code, slug: string): string => `${prefix(code)}/guides/${slug}/`;
export const docsPath = (code: Code): string => `${prefix(code)}/docs/`;
export const docPath = (code: Code, slug: string): string => `${prefix(code)}/docs/${slug}/`;
export const testsPath = (code: Code): string => `${prefix(code)}/tests/`;
export const brandPath = (code: Code): string => `${prefix(code)}/brand/`;
export const licencePath = (code: Code): string => `${prefix(code)}/licence/`;
export const creditsPath = (code: Code): string => `${prefix(code)}/credits/`;
export const searchPath = (code: Code): string => `${prefix(code)}/search.json`;
export const legalPath = (code: Code, slug: string): string => `${prefix(code)}/${slug}/`;
