import { describe, expect, test } from 'bun:test';
import { latestHardware, parseCoverage, parseHardware, parseJunit } from '../src/lib/campaign/reports.ts';

describe('reports', () => {
	test('JUnit', () => {
		const runs = parseJunit(
			`<testsuites><testsuite name="a::ui"><testcase name="one" time="0.25"/><testcase name="two" time="1"><failure message="boom">left &lt; right</failure></testcase><testcase name="three"><skipped/></testcase></testsuite></testsuites>`,
			'linux'
		);
		expect(runs.map((r) => r.outcome)).toEqual(['passed', 'failed', 'skipped']);
		expect(runs[0]).toMatchObject({ suite: 'a::ui', name: 'one', ms: 250, platform: 'linux' });
		expect(runs[1]?.message).toBe('boom\nleft < right');
	});

	test('coverage is grouped by crate', () => {
		const file = (filename: string, count: number, covered: number) => ({ filename, summary: { lines: { count, covered } } });
		const source = JSON.stringify({ data: [{ files: [file('/x/crates/ui/src/a.rs', 10, 5), file('/x/crates/ui/src/b.rs', 10, 10), file('/x/app/tests/c.rs', 9, 9)] }] });
		expect(parseCoverage(source)).toEqual([{ name: 'crates/ui', covered: 15, total: 20 }]);
	});

	const session = (results: string, date = '2026-12-20') => `date: ${date}\ntester: ana\nconsole: Pro II\nfirmware: 1.7.10\nresults:\n${results}`;
	const known = new Set(['E03-01', 'E03-02']);

	test('hardware sessions keep the firmware as written', () => {
		const [run] = parseHardware('s.yaml', session('  - { id: E03-01, result: passed }'), known);
		expect(run?.session?.firmware).toBe('1.7.10');
	});

	test('hardware mistakes name the file', () => {
		const read = (results: string, date?: string) => () => parseHardware('s.yaml', session(results, date), known);
		expect(read('  - { id: E09-01, result: passed }')).toThrow('s.yaml: "E09-01" is not a hardware line');
		expect(read('  - { id: E03-01, result: failed }')).toThrow('say what happened');
		expect(read('  - { id: E03-01, result: ok }')).toThrow('must be passed, failed or skipped');
		expect(read('  - { id: E03-01, result: passed }', 'yesterday')).toThrow('is not a date');
	});

	test('the latest session wins', () => {
		const runs = ['2026-12-21', '2026-12-20'].flatMap((date, i) =>
			parseHardware(`${i}.yaml`, session(`  - { id: E03-01, result: ${i ? 'passed' : 'skipped'} }`, date), known)
		);
		expect(latestHardware(runs).map((r) => r.session?.date)).toEqual(['2026-12-21']);
	});
});
