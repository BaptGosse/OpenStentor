import { defineParams } from '@sveltejs/kit/params';
import { PREFIXED } from '#lib/lang/languages.ts';

export const params = defineParams({
	/** The first part of the address of every language but the default. */
	lang: (param) => (PREFIXED.includes(param) ? param : undefined)
});
