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
	'cargo +1.92 check -p openstentor-protocol -p openstentor-device --locked'
];
const ALIASES: Record<string, string[]> = {
	'just lint': ALWAYS.slice(0, 2),
	'just deny': ALWAYS.slice(2, 3)
};
const TOOLS = ['cargo fmt', 'cargo clippy', 'cargo deny', 'desktop-file-validate', 'appstreamcli', 'shellcheck', 'actionlint', 'typos', 'rpmspec'];
const MESSAGE_LIMIT = 6000;

const isSafe = (command: string) => TOOLS.some((t) => command.startsWith(`${t} `)) && !/[;&|<>$\\'"*?()[\]{}]/.test(command);

function clippyMessages(output: string): string {
	return output
		.split('\n')
		.flatMap((line) => {
			try {
				const entry = JSON.parse(line) as { reason?: string; message?: { level: string; rendered?: string } };
				const message = entry.reason === 'compiler-message' ? entry.message : undefined;
				return message && ['warning', 'error'].includes(message.level) ? [message.rendered ?? ''] : [];
			} catch {
				return [];
			}
		})
		.join('\n');
}

function execute(command: string): Run {
	const clippy = command.startsWith('cargo clippy ');
	const words = (clippy ? command.replace(' -- ', ' --message-format=json -- ') : command).split(/\s+/);
	const run: Run = { kind: 'static', suite: words[0] === 'cargo' ? `cargo ${words[1]}` : (words[0] ?? ''), name: command, command, outcome: 'passed', ms: null };
	if (!Bun.which(words[0] ?? '')) return { ...run, outcome: 'skipped', message: `${words[0]} is not installed` };
	const start = performance.now();
	const result = Bun.spawnSync(words, { cwd: ROOT, stdout: 'pipe', stderr: 'pipe' });
	run.ms = Math.round(performance.now() - start);
	if (result.exitCode !== 0) {
		const stdout = result.stdout.toString();
		const details = (clippy && clippyMessages(stdout)) || `${stdout}\n${result.stderr.toString()}`;
		run.outcome = 'failed';
		run.message = details.trim().slice(0, MESSAGE_LIMIT) || `exit code ${result.exitCode}`;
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
const runs = [...commands].map(execute);
for (const alias of aliases) {
	const parts = runs.filter((r) => ALIASES[alias]?.includes(r.command ?? ''));
	runs.push(...parts.map((part) => ({ ...part, command: alias })));
}
writeFileSync(out, JSON.stringify({ runs }, null, '\t'));
for (const run of runs) console.log(`${run.outcome.padEnd(8)}${run.command}`);
if (runs.some((r) => r.outcome === 'failed')) process.exit(1);
