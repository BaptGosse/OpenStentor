import { describe, expect, test } from 'bun:test';
import { evaluate, isLinkable, parseCargoTest, plainCommands } from '../src/lib/campaign/match.ts';
import type { Check, Kind, Outcome, Run } from '../src/lib/campaign/types.ts';

const line = (kind: Kind, check: string): Check => ({ id: 'E03-01', epic: '03', kind, check, expected: 'ok', file: 'f', line: 1 });
const unit = (suite: string, name: string, outcome: Outcome = 'passed'): Run => ({ kind: 'unit', suite, name, outcome, ms: 1 });

describe('cargo commands', () => {
	test('options', () => {
		expect(parseCargoTest('cargo test -p a --test b c -- --exact')).toEqual({ package: 'a', binary: 'b', filters: ['c'], exact: true });
		expect(parseCargoTest('cargo nextest run --package=a --lib')).toEqual({ package: 'a', binary: null, filters: [], exact: false });
		expect(parseCargoTest('cargo build')).toBeNull();
	});
});

describe('result of a line', () => {
	const runs = [unit('a', 'prefs::one'), unit('a::ui', 'opens'), unit('b', 'prefs::two', 'failed')];

	test('only the named package counts', () => {
		expect(evaluate(line('unit', '`cargo test -p a prefs`'), runs).state).toBe('passed');
		expect(evaluate(line('unit', '`cargo test -p b prefs`'), runs).state).toBe('failed');
		expect(evaluate(line('unit', '`cargo test prefs`'), runs).state).toBe('failed');
	});

	test('nothing that ran is not a pass', () => {
		expect(evaluate(line('unit', '`cargo test -p a missing`'), runs).state).toBe('not-run');
		expect(evaluate(line('unit', 'read the code'), runs).state).toBe('not-run');
	});

	test('every named test must have run', () => {
		expect(evaluate(line('unit', '`cargo test -p a prefs`, `cargo test -p a missing`'), runs).state).toBe('not-run');
	});

	test('a skipped test is not a pass', () => {
		expect(evaluate(line('unit', '`cargo test -p a`'), [unit('a', 'x'), unit('a', 'y', 'skipped')]).state).toBe('not-run');
	});

	test('test names with a wildcard', () => {
		expect(evaluate(line('unit', '`prefs::one`'), runs).state).toBe('passed');
		expect(evaluate(line('unit', '`prefs::*`'), runs).state).toBe('failed');
		expect(evaluate(line('unit', '`refs::one`'), runs).state).toBe('not-run');
	});

	test('the name of a test alone', () => {
		const alone = [unit('a', 'session::tests::a_lost_console_comes_back'), unit('a::ui', 'it_opens_at_once')];
		expect(evaluate(line('unit', '`a_lost_console_comes_back`, `it_opens_at_once`'), alone).state).toBe('passed');
		expect(evaluate(line('unit', '`lost_console_comes_back`'), alone).state).toBe('not-run');
		expect(evaluate(line('unit', '`a_lost_console_comes_back`, `it_is_gone_now`'), alone).state).toBe('not-run');
		expect(isLinkable(line('unit', '`a_lost_console_comes_back`'))).toBe(true);
		expect(isLinkable(line('unit', 'the property `mix_level`'))).toBe(false);
	});

	test('the files of the site and of the Companion module', () => {
		const files = [unit('tests/version.test.ts', 'a'), unit('test/state.test.ts', 'b'), unit('test/client.test.ts', 'c', 'failed')];
		expect(evaluate(line('unit', '`bun test tests/version.test.ts` in `site/`'), files).state).toBe('passed');
		expect(evaluate(line('unit', 'The state: `state.get` (`test/state.test.ts`)'), files).state).toBe('passed');
		expect(evaluate(line('unit', 'Both (`test/state.test.ts`, `test/client.test.ts`)'), files).state).toBe('failed');
		expect(evaluate(line('unit', 'Both (`test/state.test.ts`, `test/meter.test.ts`)'), files).state).toBe('not-run');
		expect(isLinkable(line('unit', 'The state (`test/state.test.ts`)'))).toBe(true);
	});

	test('a function named next to a command is not a test', () => {
		expect(evaluate(line('unit', '`cargo test -p a prefs` covers `Controller::reset`'), runs).state).toBe('passed');
	});

	test('a command with conditions around it proves nothing', () => {
		const run: Run = { kind: 'static', suite: 'x', name: 'x', command: 'x --check', outcome: 'passed', ms: 1 };
		expect(evaluate(line('static', '`x --check`'), [run]).state).toBe('passed');
		expect(evaluate(line('static', '`x --check` once published'), [run]).state).toBe('not-run');
		expect(evaluate(line('static', '`x --check` once published'), [{ ...run, proves: ['E03-01'] }]).state).toBe('passed');
		expect(plainCommands('`a` and `b`')).toEqual(['a', 'b']);
		expect(isLinkable(line('static', 'look at the icon'))).toBe(false);
	});

	test('a report of another kind never counts', () => {
		expect(evaluate(line('hardware', 'move a fader'), [{ ...unit('a', 'x'), proves: ['E03-01'] }]).state).toBe('not-run');
	});
});
