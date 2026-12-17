import { language, type Code } from '#lib/lang/languages.ts';

export const formatDate = (iso: string, code: Code = 'en') =>
	new Intl.DateTimeFormat(language(code).formats, { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' }).format(new Date(iso));

export function formatDuration(ms: number | null): string {
	if (ms === null) return '';
	if (ms < 1000) return `${ms} ms`;
	return ms < 60_000 ? `${(ms / 1000).toFixed(1)} s` : `${Math.floor(ms / 60_000)} min ${Math.round((ms % 60_000) / 1000)} s`;
}

export function formatSize(bytes: number, code: Code = 'en'): string {
	const { formats, size } = language(code);
	const [unit, value] = bytes < 1_000_000 ? [size.kilo, Math.round(bytes / 1000)] : [size.mega, Math.round(bytes / 100_000) / 10];
	return `${value.toLocaleString(formats)} ${unit}${size.byte}`;
}

export const plural = (count: number, one: string, many = `${one}s`) => `${count} ${count === 1 ? one : many}`;
