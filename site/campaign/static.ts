/**
 * Runs the static checks and writes `{ "runs": Run[] }`.
 * The commands are the ones of the test book that use a known tool and nothing but a command.
 */
import { writeFileSync } from 'node:fs';
import { loadBook, ROOT } from '../src/lib/campaign/load.ts';
import { plainCommands } from '../src/lib/campaign/match.ts';
import type { Run } from '../src/lib/campaign/types.ts';
import { options } from './args.ts';

const ALWAYS = [
	'cargo fmt --all -- --check',
	'cargo clippy --workspace --all-targets --locked -- -D warnings',
	'cargo deny check',
	'cargo +1.92 check -p openstentor-protocol -p openstentor-device --locked',
	'python3 -B tools/translations.py check',
	'python3 -B -m unittest discover -s tools'
];
const ALIASES: Record<string, string[]> = {
	'just lint': ALWAYS.slice(0, 2),
	'just deny': ALWAYS.slice(2, 3),
	// Clippy checks everything that `cargo check` does.
	'cargo check --workspace --all-targets': ALWAYS.slice(1, 2),
	'just translations-check': ALWAYS.slice(4, 5),
	'python3 tools/translations.py check': ALWAYS.slice(4, 5),
	'python3 -m unittest discover -s tools -p "test_*.py"': ALWAYS.slice(5, 6)
};
const TOOLS = ['cargo fmt', 'cargo clippy', 'cargo deny', 'desktop-file-validate', 'appstreamcli', 'shellcheck', 'actionlint', 'typos', 'rpmspec', 'sh -n', 'udevadm verify', 'packaging/repository/check-settings.sh'];
const MESSAGE_LIMIT = 6000;

const isSafe = (command: string) => TOOLS.some((t) => command === t || command.startsWith(`${t} `)) && !/[;&|<>$\\'"?()[\]{}]/.test(command);

/** The words of a command, with the files that a `folder/*.sh` stands for. */
const wordsOf = (command: string) =>
	command.split(/\s+/).flatMap((word) => (word.includes('*') ? [...new Bun.Glob(word).scanSync({ cwd: ROOT })].sort() : [word]));

type Entry = {
	reason?: string;
	target?: { src_path?: string };
	message?: { level: string; rendered?: string };
};
type Metadata = {
	packages: { id: string; name: string; manifest_path: string }[];
	resolve: { nodes: { id: string; deps: { pkg: string }[] }[] };
};

/** The packages a clippy command lints, or null when the command is not one of the plain forms. */
function clippyScope(command: string): string[] | 'all' | null {
	const words = command.split(/\s+/);
	if (words[0] !== 'cargo' || words[1] !== 'clippy') return null;
	const packages: string[] = [];
	let all = false;
	for (let i = 2; i < words.length; i++) {
		const word = words[i] ?? '';
		if (word === '--workspace') all = true;
		else if (word === '-p') packages.push(words[++i] ?? '');
		else if (word === '--') {
			if (words.slice(i + 1).join(' ') !== '-D warnings' && i + 1 < words.length) return null;
			break;
		} else if (!['--all-targets', '--locked'].includes(word)) return null;
	}
	return all || packages.length === 0 ? 'all' : packages;
}

/** Every package of the workspace with the directory of its manifest, and what each one depends on. */
function workspace(): { dirs: Map<string, string>; closure: (names: string[]) => Set<string> } {
	const result = Bun.spawnSync(['cargo', 'metadata', '--format-version', '1', '--locked'], { cwd: ROOT, stdout: 'pipe', stderr: 'pipe', maxBuffer: 1 << 28 });
	const meta = JSON.parse(result.stdout.toString()) as Metadata;
	const names = new Map(meta.packages.map((p) => [p.id, p.name]));
	const dirs = new Map(meta.packages.filter((p) => p.manifest_path.startsWith(ROOT)).map((p) => [p.name, p.manifest_path.replace(/[\\/]Cargo\.toml$/, '')]));
	const edges = new Map(meta.resolve.nodes.map((n) => [names.get(n.id) ?? n.id, n.deps.map((d) => names.get(d.pkg) ?? d.pkg)]));
	const closure = (start: string[]) => {
		const seen = new Set<string>();
		const todo = [...start];
		for (let name = todo.pop(); name !== undefined; name = todo.pop()) {
			if (seen.has(name)) continue;
			seen.add(name);
			todo.push(...(edges.get(name) ?? []));
		}
		return seen;
	};
	return { dirs, closure };
}

/**
 * One clippy over the whole workspace answers every plain clippy command: a command is clean when no
 * warning or error comes from the packages it selects or from the workspace packages they depend on.
 */
function clippyRuns(commands: string[]): Run[] {
	const command = 'cargo clippy --workspace --all-targets --locked --message-format=json -- -D warnings';
	if (!Bun.which('cargo')) return commands.map((c) => ({ kind: 'static', suite: 'cargo clippy', name: c, command: c, outcome: 'skipped', ms: null, message: 'cargo is not installed' }));
	const start = performance.now();
	const result = Bun.spawnSync(command.split(' '), { cwd: ROOT, stdout: 'pipe', stderr: 'pipe', maxBuffer: 1 << 30 });
	const ms = Math.round(performance.now() - start);
	const { dirs, closure } = workspace();
	const owner = (file: string) => [...dirs].filter(([, dir]) => file.startsWith(`${dir}/`)).sort((a, b) => b[1].length - a[1].length)[0]?.[0];
	const byPackage = new Map<string, string[]>();
	const other: string[] = [];
	for (const line of result.stdout.toString().split('\n')) {
		let entry: Entry;
		try {
			entry = JSON.parse(line) as Entry;
		} catch {
			continue;
		}
		const message = entry.reason === 'compiler-message' ? entry.message : undefined;
		if (!message || !['warning', 'error'].includes(message.level)) continue;
		const name = entry.target?.src_path ? owner(entry.target.src_path) : undefined;
		if (name) byPackage.set(name, [...(byPackage.get(name) ?? []), message.rendered ?? '']);
		else other.push(message.rendered ?? '');
	}
	const failed = result.exitCode !== 0;
	const unexplained = failed && byPackage.size === 0 && other.length === 0;
	return commands.map((c) => {
		const scope = clippyScope(c);
		const wanted = scope === 'all' || scope === null ? new Set(dirs.keys()) : closure(scope);
		const found = [...byPackage].filter(([name]) => wanted.has(name)).flatMap(([, rendered]) => rendered);
		if (scope === 'all') found.push(...other);
		const details = unexplained ? `${result.stdout.toString()}\n${result.stderr.toString()}` : found.join('\n');
		const run: Run = { kind: 'static', suite: 'cargo clippy', name: c, command: c, outcome: 'passed', ms };
		if (found.length > 0 || unexplained) {
			run.outcome = 'failed';
			run.message = details.trim().slice(0, MESSAGE_LIMIT) || `exit code ${result.exitCode}`;
		}
		return run;
	});
}

function execute(command: string): Run {
	const words = wordsOf(command);
	const run: Run = { kind: 'static', suite: words[0] === 'cargo' ? `cargo ${words[1]}` : (words[0] ?? ''), name: command, command, outcome: 'passed', ms: null };
	if (!Bun.which(words[0] ?? '', { cwd: ROOT })) return { ...run, outcome: 'skipped', message: `${words[0]} is not installed` };
	const start = performance.now();
	const result = Bun.spawnSync(words, { cwd: ROOT, stdout: 'pipe', stderr: 'pipe' });
	run.ms = Math.round(performance.now() - start);
	if (result.exitCode !== 0) {
		run.outcome = 'failed';
		run.message = `${result.stdout.toString()}\n${result.stderr.toString()}`.trim().slice(0, MESSAGE_LIMIT) || `exit code ${result.exitCode}`;
	}
	return run;
}

const get = options(['out']);
const out = get('out')[0] ?? 'static.json';
const commands = new Set(ALWAYS);
const aliases = new Set<string>();
for (const check of loadBook().flatMap((e) => e.checks)) {
	if (check.kind !== 'static') continue;
	for (const command of plainCommands(check.check)) {
		if (ALIASES[command]) aliases.add(command);
		else if (isSafe(command)) commands.add(command);
	}
}
const clippy = [...commands].filter((c) => clippyScope(c) !== null);
const runs = [...clippyRuns(clippy), ...[...commands].filter((c) => !clippy.includes(c)).map(execute)];
for (const alias of aliases) {
	const parts = runs.filter((r) => ALIASES[alias]?.includes(r.command ?? ''));
	runs.push(...parts.map((part) => ({ ...part, command: alias })));
}
writeFileSync(out, JSON.stringify({ runs }, null, '\t'));
for (const run of runs) console.log(`${run.outcome.padEnd(8)}${run.command}`);
if (runs.some((r) => r.outcome === 'failed')) process.exit(1);
