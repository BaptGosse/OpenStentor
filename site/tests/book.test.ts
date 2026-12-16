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

	test('ignores other tables and code blocks', () => {
		const other = '\n| Name | Value |\n|---|---|\n| a | b |\n\n```\n| Id | nothing |\n```\n';
		expect(book(table('| E03-01 | unit | x | y | to run |') + other)[0]?.checks).toHaveLength(1);
	});
});
