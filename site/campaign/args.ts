/** Reads `--name value` options; an option given twice keeps every value. */
export function options(allowed: string[]): (name: string) => string[] {
	const found = new Map<string, string[]>();
	const args = process.argv.slice(2);
	for (let i = 0; i < args.length; i += 2) {
		const name = args[i]?.replace(/^--/, '') ?? '';
		const value = args[i + 1];
		if (!args[i]?.startsWith('--') || !allowed.includes(name) || value === undefined) {
			console.error(`usage: ${allowed.map((a) => `--${a} VALUE`).join(' ')}`);
			process.exit(2);
		}
		found.set(name, [...(found.get(name) ?? []), value]);
	}
	return (name) => found.get(name) ?? [];
}
