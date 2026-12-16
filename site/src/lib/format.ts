const day = new Intl.DateTimeFormat('en-GB', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' });

export const formatDate = (iso: string) => day.format(new Date(iso));

export function formatDuration(ms: number | null): string {
	if (ms === null) return '';
	if (ms < 1000) return `${ms} ms`;
	return ms < 60_000 ? `${(ms / 1000).toFixed(1)} s` : `${Math.floor(ms / 60_000)} min ${Math.round((ms % 60_000) / 1000)} s`;
}

export function formatSize(bytes: number, lang: 'en' | 'fr' = 'en'): string {
	const [unit, value] = bytes < 1_000_000 ? ['k', Math.round(bytes / 1000)] : ['M', Math.round(bytes / 100_000) / 10];
	return `${value.toLocaleString(lang)}\u00a0${unit}${lang === 'fr' ? 'o' : 'B'}`;
}

export const plural = (count: number, one: string, many = `${one}s`) => `${count} ${count === 1 ? one : many}`;
