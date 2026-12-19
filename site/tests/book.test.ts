import { describe, expect, test } from 'bun:test';
import { BookError, cells, parseBook } from '../src/lib/campaign/book.ts';

const table = (...rows: string[]) => `# Epic 3: Design\n\n| Id | Kind | Check | Expected | Result |\n|----|------|-------|----------|--------|\n${rows.join('\n')}\n`;
const book = (source: string, file = 'docs/tests/03-design.md') => parseBook([{ file, source }]);

function problems(source: string, file?: string): string[] {
	try {
		book(source, file);
		return [];
	} catch (error) {
		return error instanceof BookError ? error.problems : [String(error)];
	}
}

describe('test book', () => {
	test('reads a table and its position', () => {
		const [epic] = book(table('| E03-01 | unit | `cargo test a` | all pass | to run |'));
		expect(epic?.title).toBe('Design');
		expect(epic?.checks[0]).toMatchObject({ id: 'E03-01', kind: 'unit', line: 5 });
	});

	test('keeps pipes that are escaped or in code', () => {
		expect(cells('| a \\| b | `c | d` |')).toEqual(['a | b', '`c | d`']);
	});

	test('names the file and the line of each mistake', () => {
		const found = problems(table('| E03-01 | manual | x | y | to run |', '| E04-01 | unit | x | y | passed |', '| E03-03 | unit | x |'));
		expect(found).toHaveLength(4);
		expect(found[0]).toStartWith('docs/tests/03-design.md:5: unknown kind "manual"');
		expect(found.every((p) => /^docs\/tests\/03-design\.md:\d+: /.test(p))).toBe(true);
	});

	test('refuses a duplicate, a wrong file name and a missing table', () => {
		const row = '| E03-01 | unit | x | y | to run |';
		expect(problems(table(row, row))).toEqual(['docs/tests/03-design.md:6: E03-01 is already used at docs/tests/03-design.md:5']);
		expect(problems(table(row), 'docs/tests/design.md')).not.toBeEmpty();
		expect(problems('# Epic 3: Design\n')).not.toBeEmpty();
	});

	test('refuses a row that an empty line cut from its table', () => {
		const cut = table('| E03-01 | unit | x | y | to run |') + '\n| E03-02 | unit | x | y | to run |\n';
		expect(problems(cut)).toEqual(['docs/tests/03-design.md:7: E03-02 is outside a table, remove the empty line above it']);
	});

	test('ignores other tables and code blocks', () => {
		const other = '\n| Name | Value |\n|---|---|\n| a | b |\n\n```\n| Id | nothing |\n```\n';
		expect(book(table('| E03-01 | unit | x | y | to run |') + other)[0]?.checks).toHaveLength(1);
	});
});

describe('the real test book', () => {
	test('every file of docs/tests has a named area on the results page, and every area has a file', async () => {
		const { loadBook } = await import('../src/lib/campaign/load.ts');
		const { AREAS, isArea } = await import('../src/lib/campaign/areas.ts');
		const numbers = loadBook().map((epic) => epic.number);
		expect(numbers.filter((number) => !isArea(number))).toEqual([]);
		expect(AREAS.filter((area) => !numbers.includes(area))).toEqual([]);
	});

	test('every result noted on a console is tied to a hardware line', async () => {
		const { loadBook, loadHardware } = await import('../src/lib/campaign/load.ts');
		expect(loadHardware(loadBook())).not.toBeEmpty();
	});

	test('the scenarios of the campaign prove only lines that exist and that are end-to-end lines', async () => {
		const { loadBook } = await import('../src/lib/campaign/load.ts');
		const kinds = new Map(loadBook().flatMap((epic) => epic.checks.map((check) => [check.id, check.kind] as const)));
		const scenarios = (await Bun.file(new URL('../campaign/scenarios.json', import.meta.url)).json()) as { scenarios: { name: string; proves?: string[] }[] };
		const wrong = scenarios.scenarios.flatMap((scenario) => (scenario.proves ?? []).filter((id) => kinds.get(id) !== 'e2e').map((id) => `${scenario.name}: ${id}`));
		expect(wrong).toEqual([]);
	});
});
