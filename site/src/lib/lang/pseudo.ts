/**
 * A language made from English to try the layout: every word longer by about a third, with accents.
 * It is never published: the list of languages holds it only when `PSEUDO=1`.
 */
const LOOKALIKES: Record<string, string> = {
	a: 'á', e: 'é', i: 'í', o: 'ô', u: 'ü', c: 'ç', n: 'ñ', y: 'ý', s: 'š', z: 'ž', l: 'ł', d: 'đ',
	A: 'Á', E: 'É', I: 'Í', O: 'Ô', U: 'Ü', C: 'Ç', N: 'Ñ', Y: 'Ý', S: 'Š', Z: 'Ž', L: 'Ł', D: 'Đ'
};
const VOWELS = /[aeiouAEIOU]/;

/** Names, systems and terms that no language changes. */
const KEPT = new Set(['OpenStentor', 'RØDECaster', 'RØDE', 'Linux', 'Windows', 'macOS', 'BSD', 'FreeBSD', 'OpenBSD', 'NetBSD', 'DragonFly', 'PipeWire', 'Fedora', 'Debian', 'Ubuntu', 'Arch', 'GitHub', 'SHA', 'USB', 'RISC', 'ARM', 'Intel', 'AMD', 'Rust', 'Pro', 'II', 'EQ', 'MIDI']);
const SKIPPED_KEYS = new Set(['slug', 'id', 'modified', 'code', 'href']);

/** Lengthens a word by a third: the extra letters repeat its first vowel. */
function word(value: string): string {
	if (KEPT.has(value) || value.length < 3) return value;
	const marked = [...value].map((letter) => LOOKALIKES[letter] ?? letter).join('');
	const at = [...value].findIndex((letter) => VOWELS.test(letter));
	const extra = Math.ceil(value.length * 0.36);
	const letters = [...marked];
	const filler = letters[at >= 0 ? at : 0]?.toLowerCase() ?? 'e';
	letters.splice(at >= 0 ? at : 0, 0, ...Array.from({ length: extra }, () => filler));
	return letters.join('');
}

/** A text in the pseudo-language, with its marks, code, links, line breaks and kept names left as they are. */
export function pseudoText(text: string): string {
	return text
		.split(/(`[^`]*`|\]\([^)]*\)|\{\w+\})/g)
		.map((part) => (part.startsWith('`') || part.startsWith('](') || part.startsWith('{') ? part : part.replace(/[\p{L}]+(?:[’'-][\p{L}]+)*(?!\p{L}|\.\p{L}|[\d_/\\:=])/gu, (match, offset: number, whole: string) => (/[\d_./\\:=]/.test(whole[offset - 1] ?? '') ? match : word(match)))))
		.join('');
}

export function pseudo<T>(value: T, key = ''): T {
	if (typeof value === 'string') return (SKIPPED_KEYS.has(key) ? value : pseudoText(value)) as T;
	if (typeof value === 'function') return ((...args: unknown[]) => pseudo((value as (...rest: unknown[]) => unknown)(...args))) as T;
	if (Array.isArray(value)) return value.map((item) => pseudo(item, key)) as T;
	if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([name, item]) => [name, pseudo(item, name)])) as T;
	return value;
}
