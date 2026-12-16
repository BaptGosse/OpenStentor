import { REPOSITORY } from '../config.ts';

/**
 * While the repository is private, the commands that name it are left out of the text, and a block of code that has nothing left goes with them.
 * The link to it, and to the files in it, become plain words in `linker`.
 */
export function withoutRepository(markdown: string, open: boolean): string {
	if (open) return markdown;
	const lines: string[] = [];
	let fence: string[] | null = null;
	for (const line of markdown.split('\n')) {
		if (/^\s*```/.test(line)) {
			if (fence) {
				if (fence.some((code) => code.trim())) lines.push(...fence, line);
				else lines.pop();
				fence = null;
			} else {
				fence = [];
				lines.push(line);
			}
			continue;
		}
		if (fence) {
			if (!line.includes(REPOSITORY) && !/--git\b/.test(line)) fence.push(line);
		} else lines.push(line);
	}
	return lines.join('\n');
}
