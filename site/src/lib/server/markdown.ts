import { Marked, type Token, type Tokens } from 'marked';
import type { Rule } from '#lib/lang/typography.ts';

export interface Heading {
	depth: number;
	text: string;
	id: string;
}

export interface Section {
	heading: string;
	id: string;
	text: string;
}

export interface Rendered {
	html: string;
	headings: Heading[];
	sections: Section[];
}

const escapeHtml = (text: string) =>
	text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

const plain = (html: string) =>
	html
		.replace(/<[^>]+>/g, '')
		.replace(/&lt;/g, '<')
		.replace(/&gt;/g, '>')
		.replace(/&quot;/g, '"')
		.replace(/&#39;/g, "'")
		.replace(/&amp;/g, '&');

/** Same anchors as GitHub, so that links written for the repository keep working. */
function slugger(): (text: string) => string {
	const used = new Map<string, number>();
	return (text) => {
		const base = text
			.toLowerCase()
			.trim()
			.replace(/[^\p{L}\p{N}\s_-]/gu, '')
			.replace(/\s/g, '-');
		const count = used.get(base) ?? 0;
		used.set(base, count + 1);
		return count ? `${base}-${count}` : base;
	};
}

/** Where a link leads: an address, the same with a word to put after the link, or nowhere. */
export type Target = string | { href: string; note: string } | null;

export interface Options {
	/** The anchors of the titles, by their place in the page: those of the page in English, so that an address with an anchor works in every language. */
	ids?: readonly string[];
	/** The rule that sets the words of the page right for its language. Code is never given to it. */
	typeset?: Rule;
	/** Name of the region that holds a table, for screen readers. */
	table?: string;
}

/** Applies a rule to the words of a text, and to nothing else: not the code, not the addresses. */
function typeset(rule: Rule): (token: Token) => void {
	return (token) => {
		if (token.type === 'text' && !('tokens' in token && token.tokens)) token.text = rule(token.text);
	};
}

/** Renders a document of the repository. `link` rewrites the relative links; a link it gives no address to is shown as its words. */
export function render(source: string, link: (href: string) => Target, options: Options = {}): Rendered {
	const slug = slugger();
	const headings: Heading[] = [];
	const marked = new Marked({ gfm: true });
	if (options.typeset) marked.use({ walkTokens: typeset(options.typeset) });
	marked.use({
		renderer: {
			heading({ tokens, depth }: Tokens.Heading) {
				const html = this.parser.parseInline(tokens);
				const text = plain(html);
				const id = options.ids ? (options.ids[headings.length] ?? '') : slug(text);
				headings.push({ depth, text, id });
				if (depth === 1) return '';
				return `<h${depth} id="${id}"><a href="#${id}">${html}</a></h${depth}>\n`;
			},
			link({ href, tokens }: Tokens.Link) {
				const target = link(href);
				const words = this.parser.parseInline(tokens);
				if (target === null) return words;
				const [to, note] = typeof target === 'string' ? [target, ''] : [target.href, ` (${escapeHtml(target.note)})`];
				return `<a href="${escapeHtml(to)}">${words}</a>${note}`;
			},
			table(token: Tokens.Table) {
				const row = (cells: Tokens.TableCell[], tag: 'th' | 'td') =>
					`<tr>${cells.map((c) => `<${tag}${tag === 'th' ? ' scope="col"' : ''}>${this.parser.parseInline(c.tokens)}</${tag}>`).join('')}</tr>`;
				return `<div class="scroll" role="region" aria-label="${escapeHtml(options.table ?? 'Table')}" tabindex="0"><table><thead>${row(token.header, 'th')}</thead><tbody>${token.rows.map((r) => row(r, 'td')).join('')}</tbody></table></div>\n`;
			},
			code({ text }: Tokens.Code) {
				return `<pre><code>${escapeHtml(text)}</code></pre>\n`;
			}
		}
	});
	const html = marked.parse(source, { async: false });
	if (options.ids && options.ids.length !== headings.length) throw new Error(`The page has ${headings.length} titles and its model has ${options.ids.length}: a translation keeps the titles of the English page, one for one.`);

	const sections: Section[] = html.split(/(?=<h[2-4] id=")/).map((part) => {
		const id = /^<h[2-4] id="([^"]*)"/.exec(part)?.[1] ?? '';
		const heading = headings.find((h) => h.id === id)?.text ?? headings[0]?.text ?? '';
		const body = part.replace(/^<h[2-4].*?<\/h[2-4]>/s, '').replace(/<\/(td|th|p|li)>/g, ' ');
		return { heading, id, text: plain(body).replace(/\s+/g, ' ').trim() };
	});
	return { html, headings, sections };
}

/** Renders one line of Markdown, for table cells. */
export function inline(source: string, rule?: Rule): string {
	const marked = new Marked({ gfm: true });
	if (rule) marked.use({ walkTokens: typeset(rule) });
	marked.use({
		renderer: {
			link({ href, tokens }) {
				const text = this.parser.parseInline(tokens);
				return /^https?:/i.test(href) ? `<a href="${escapeHtml(href)}">${text}</a>` : text;
			}
		}
	});
	return marked.parseInline(source, { async: false });
}
