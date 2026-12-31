/**
 * Drives the application in demo mode and writes `e2e.json` and the screenshots in `--out`.
 * `--screenshots-only yes` keeps the scenarios that take one and names the files for the site.
 */
import { existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { pngSize } from '../src/lib/campaign/png.ts';
import type { Run } from '../src/lib/campaign/types.ts';
import { options } from './args.ts';

interface Scenario {
	name: string;
	args: string[];
	/** File name without extension; the page must be drawn, not blank. */
	screenshot?: string;
	/** Pixels for one unit of the interface, for pictures that are shown large. */
	scale?: number;
	/** Regular expression the standard output must match. */
	stdout?: string;
	/** Regular expression the standard error must match. */
	stderr?: string;
	exitCode?: 'failure';
	/** Lines of the test book this scenario proves by its assertions alone. */
	proves?: string[];
}

const get = options(['binary', 'out', 'screenshots-only']);
const binary = resolve(get('binary')[0] ?? '../target/debug/openstentor');
const out = resolve(get('out')[0] ?? 'e2e');
const screenshotsOnly = get('screenshots-only')[0] === 'yes';
mkdirSync(out, { recursive: true });

const { scenarios } = JSON.parse(readFileSync(new URL('scenarios.json', import.meta.url), 'utf8')) as { scenarios: Scenario[] };
const home = mkdtempSync(join(tmpdir(), 'openstentor-e2e-'));
const environment = {
	...process.env,
	XDG_CACHE_HOME: join(home, 'cache'),
	XDG_CONFIG_HOME: join(home, 'config'),
	XDG_DATA_HOME: join(home, 'data'),
	SLINT_BACKEND: 'winit-software'
};

function play(scenario: Scenario): Run {
	const args = [...scenario.args];
	const image = scenario.screenshot ? join(out, `${scenario.screenshot}.png`) : null;
	if (image) args.push('--screenshot', image);
	const start = performance.now();
	const result = Bun.spawnSync([binary, ...args], { env: { ...environment, SLINT_SCALE_FACTOR: String(scenario.scale ?? 1) }, stdout: 'pipe', stderr: 'pipe', timeout: 60_000 });
	const problems: string[] = [];
	if (result.exitCode === null || (result.exitCode !== 0) !== (scenario.exitCode === 'failure')) {
		problems.push(`exit code ${result.exitCode ?? 'none (stopped after 60 s)'}`, result.stderr.toString().trim());
	}
	if (scenario.stdout && !new RegExp(scenario.stdout).test(result.stdout.toString())) {
		problems.push(`the output does not match ${scenario.stdout}`, result.stdout.toString().trim());
	}
	if (scenario.stderr && !new RegExp(scenario.stderr).test(result.stderr.toString())) {
		problems.push(`the error does not match ${scenario.stderr}`, result.stderr.toString().trim());
	}
	if (image) {
		const bytes = existsSync(image) ? readFileSync(image) : null;
		if (!bytes || !pngSize(bytes)) problems.push('no screenshot was written');
		else if (bytes.length < 10_000) problems.push(`the screenshot looks blank (${bytes.length} bytes)`);
	}
	const run: Run = {
		kind: 'e2e',
		suite: 'demo mode',
		name: scenario.name,
		command: `openstentor ${scenario.args.join(' ')}`,
		outcome: problems.length ? 'failed' : 'passed',
		ms: Math.round(performance.now() - start)
	};
	if (problems.length) run.message = problems.filter(Boolean).join('\n').slice(0, 6000);
	if (scenario.proves) run.proves = scenario.proves;
	if (image && existsSync(image)) run.evidence = [`${scenario.screenshot}.png`];
	return run;
}

const runs = scenarios.filter((s) => !screenshotsOnly || s.screenshot).map(play);
if (!screenshotsOnly) writeFileSync(join(out, 'e2e.json'), JSON.stringify({ runs }, null, '\t'));
for (const run of runs) console.log(`${run.outcome.padEnd(8)}${run.name}${run.message ? `\n${run.message}` : ''}`);
if (runs.some((r) => r.outcome !== 'passed')) process.exit(1);
