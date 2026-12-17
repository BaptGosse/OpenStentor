/**
 * The pieces of a headline that may not be cut by a line break.
 * Where words are written with spaces, a piece is a word. Chinese has none: its pieces are its words as the browser knows them.
 */
export function pieces(line: string, tag = 'zh'): string[] {
	if (!/\p{Script=Han}/u.test(line)) return line.split(' ');
	const found: string[] = [];
	for (const { segment, isWordLike } of new Intl.Segmenter(tag, { granularity: 'word' }).segment(line)) {
		if (!segment.trim()) continue;
		if (!isWordLike && found.length) found[found.length - 1] += segment;
		else found.push(segment);
	}
	return found;
}
