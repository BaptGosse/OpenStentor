<script lang="ts" module>
	import animated from '../../../../assets/logo/openstentor-mark-animated.svg?raw';
</script>

<script lang="ts">
	import type { BrandCopy } from '#lib/lang/types.ts';
	import { formatSize } from '#lib/format.ts';
	import { generated } from '#lib/generated.ts';
	import { typo } from '#lib/i18n.ts';
	import { ARCHIVE, DRAWINGS, FOLDER, GUIDELINES, pngName, svgName, TOKENS, type Drawing } from './kit.ts';

	let { text, lang, weights }: { text: BrandCopy['files']; lang: string; weights: { archive: number; fr: number; en: number } } = $props();

	const file = (name: string) => generated(`${FOLDER}/${name}`);

	let turns = $state(0);
	/** A picture starts its animation when it is read: another copy of the file starts it again. */
	const moving = $derived(turns ? `data:image/svg+xml,${encodeURIComponent(`${animated}<!--${turns}-->`)}` : file(svgName('mark-animated')));
</script>

{#snippet links(drawing: Drawing, name: string)}
	<span class="links">
		<a href={file(svgName(drawing))} download aria-label={`${name}, SVG`}>SVG</a>
		{#each DRAWINGS[drawing] as width, i (width)}
			<a href={file(pngName(drawing, width))} download aria-label={`${name}, ${typo(`PNG ${width} px`, lang)}`}>{i ? '' : 'PNG '}{typo(`${width} px`, lang)}</a>
		{/each}
	</span>
{/snippet}

{#snippet caption(item: keyof BrandCopy['files']['items'])}
	<strong>{typo(text.items[item].name, lang)}</strong>
	<span class="use">{typo(text.items[item].use, lang)}</span>
{/snippet}

{#snippet pair(item: 'horizontal' | 'stacked' | 'greyscale', width: number, height: number)}
	{@const drawing = item === 'greyscale' ? 'horizontal-greyscale' : item}
	<figure class={item}>
		<div class="plates">
			<div class="paper"><img src={file(svgName(`${drawing}-light-background`))} alt="" {width} {height} loading="lazy" /></div>
			<div class="ink"><img src={file(svgName(`${drawing}-dark-background`))} alt="" {width} {height} loading="lazy" /></div>
		</div>
		<figcaption>
			{@render caption(item)}
			<span class="ground">{text.light}</span>{@render links(`${drawing}-light-background`, `${text.items[item].name}, ${text.light}`)}
			<span class="ground">{text.dark}</span>{@render links(`${drawing}-dark-background`, `${text.items[item].name}, ${text.dark}`)}
		</figcaption>
	</figure>
{/snippet}

<section aria-labelledby="files">
	<h2 id="files">{typo(text.title, lang)}</h2>
	<p class="intro">{typo(text.text, lang)}</p>

	<ul class="whole">
		<li>
			<span><strong>{typo(text.everything.name, lang)}</strong> <span class="use">{typo(text.everything.use, lang)}</span></span>
			<a href={file(ARCHIVE)} download aria-label={`${text.everything.name}, ZIP, ${formatSize(weights.archive, lang)}`}>ZIP, {formatSize(weights.archive, lang)}</a>
		</li>
		<li>
			<strong>{typo(text.guidelines.name, lang)}</strong>
			<span class="links">
				<a href={file(GUIDELINES.fr)} hreflang="fr">{typo(text.guidelines.fr, lang)}, PDF, {formatSize(weights.fr, lang)}</a>
				<a href={file(GUIDELINES.en)} hreflang="en">{typo(text.guidelines.en, lang)}, PDF, {formatSize(weights.en, lang)}</a>
			</span>
		</li>
		<li>
			<strong>{typo(text.tokens, lang)}</strong>
			<span class="links">{#each TOKENS as name (name)}<a href={file(name)} download>{name}</a>{/each}</span>
		</li>
	</ul>

	<div class="plan">
		{@render pair('horizontal', 2603, 512)}
		{@render pair('stacked', 1255, 752)}

		<figure class="mark">
			<div class="paper"><img src={file(svgName('mark'))} alt="" width="512" height="512" loading="lazy" /></div>
			<figcaption>{@render caption('mark')}{@render links('mark', text.items.mark.name)}</figcaption>
		</figure>

		<figure class="voice">
			<div class="paper"><img src={file(svgName('voice'))} alt="" width="1412" height="300" loading="lazy" /></div>
			<figcaption>{@render caption('voice')}{@render links('voice', text.items.voice.name)}</figcaption>
		</figure>

		<figure class="small">
			<div class="paper">
				<!-- At its sizes, then large enough to count its bars. -->
				{#each [112, 32, 16] as size (size)}<img src={file(svgName('mark-small'))} alt="" width={size} height={size} loading="lazy" />{/each}
			</div>
			<figcaption>{@render caption('small')}{@render links('mark-small', text.items.small.name)}</figcaption>
		</figure>

		<figure class="one">
			<div class="paper"><img src={file(svgName('mark-one-colour'))} alt="" width="512" height="512" loading="lazy" /></div>
			<figcaption>{@render caption('oneColour')}{@render links('mark-one-colour', text.items.oneColour.name)}</figcaption>
		</figure>

		<figure class="moving">
			<div class="ink">
				<img src={moving} alt="" width="512" height="512" />
				<button type="button" onclick={() => turns++}>{typo(text.again, lang)}</button>
			</div>
			<figcaption>{@render caption('animated')}{@render links('mark-animated', text.items.animated.name)}</figcaption>
		</figure>

		{@render pair('greyscale', 2603, 512)}

		<figure class="grey-mark">
			<div class="paper"><img src={file(svgName('mark-greyscale'))} alt="" width="512" height="512" loading="lazy" /></div>
			<figcaption>{@render caption('greyMark')}{@render links('mark-greyscale', text.items.greyMark.name)}</figcaption>
		</figure>
	</div>
</section>

<style>
	section {
		padding: clamp(4.5rem, 10vw, 8rem) max(var(--gutter), (100% - var(--wide)) / 2);
		background: var(--mist);
	}

	h2 {
		font-size: clamp(2.25rem, 1.4rem + 3.4vw, 4.5rem);
		line-height: 1.02;
		letter-spacing: var(--os-font-tracking-headline);
	}

	.intro {
		margin-top: 1.25rem;
		color: var(--ink-2);
		font-size: 1.1875rem;
	}

	.whole {
		margin: 3rem 0 0;
		padding: 0;
		list-style: none;
	}

	.whole li {
		display: flex;
		flex-wrap: wrap;
		justify-content: space-between;
		gap: 0.375rem 2.5rem;
		padding-block: 1.125rem;
		border-top: 1px solid var(--line);
	}

	.whole strong {
		font-size: 1.125rem;
	}

	.whole li > span:first-child {
		max-width: 44rem;
	}

	.links {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem 1.25rem;
	}

	.use {
		color: var(--ink-2);
	}

	.plan {
		display: grid;
		grid-template-columns: repeat(12, minmax(0, 1fr));
		gap: clamp(2.5rem, 5vw, 4rem) clamp(1.25rem, 2.4vw, 2rem);
		margin-top: clamp(2.5rem, 5vw, 4rem);
	}

	.horizontal,
	.voice {
		grid-column: 1 / -1;
	}

	.stacked,
	.greyscale {
		grid-column: span 8;
	}

	.mark,
	.grey-mark {
		grid-column: span 4;
	}

	.small,
	.one {
		grid-column: span 3;
	}

	.moving {
		grid-column: span 6;
	}

	.plates {
		display: grid;
		grid-template-columns: 1fr 1fr;
	}

	:is(.paper, .ink) {
		position: relative;
		display: flex;
		justify-content: center;
		align-items: center;
		height: 17rem;
		padding: 2rem;
	}

	.paper {
		background: #fff;
	}

	.ink {
		background: var(--os-ink);
		color: #f5f5f7;
	}

	figure img {
		max-height: 100%;
	}

	:is(.horizontal, .greyscale) img {
		width: min(100%, 25rem);
	}

	.greyscale img {
		width: min(100%, 18rem);
	}

	.horizontal :is(.paper, .ink) {
		height: clamp(11rem, 24vw, 20rem);
	}

	.stacked img {
		width: min(100%, 15rem);
	}

	:is(.mark, .one, .moving, .grey-mark) img {
		width: 10.5rem;
		height: 10.5rem;
	}

	.voice .paper {
		height: auto;
		padding: clamp(1.5rem, 5vw, 4rem);
	}

	.voice img {
		width: 100%;
	}

	.small .paper {
		align-items: end;
		gap: 1rem;
		padding-bottom: 5rem;
	}

	figcaption {
		display: grid;
		gap: 0.25rem;
		margin-top: 1rem;
		font-size: 0.9375rem;
		line-height: 1.45;
	}

	figcaption strong {
		font-size: 1.125rem;
	}

	figcaption > .links {
		margin-top: 0.25rem;
	}

	/* The links of each ground stand under it. */
	:is(.horizontal, .stacked, .greyscale) figcaption {
		grid-template-columns: 1fr 1fr;
		column-gap: 0;
	}

	:is(.horizontal, .stacked, .greyscale) :is(strong, .use) {
		grid-column: 1 / -1;
	}

	.ground {
		grid-row: 3;
		margin-top: 0.375rem;
		font-weight: 600;
	}

	:is(.horizontal, .stacked, .greyscale) .links {
		grid-row: 4;
		margin: 0;
	}

	button {
		position: absolute;
		right: 1rem;
		bottom: 1rem;
		padding: 0.375rem 1rem;
		border: 0;
		border-radius: 99px;
		background: #f5f5f7;
		color: var(--os-ink);
		font-size: 0.9375rem;
		font-weight: 600;
	}

	button:hover {
		background: #fff;
	}

	button:focus-visible {
		outline-color: #f5f5f7;
		border-radius: 99px;
	}

	@media (prefers-reduced-motion: reduce), (scripting: none) {
		button {
			display: none;
		}
	}

	@media (max-width: 58rem) {
		.stacked,
		.greyscale {
			grid-column: 1 / -1;
		}

		:is(.mark, .small, .one, .moving, .grey-mark) {
			grid-column: span 6;
		}

		.moving {
			order: -1;
		}

		.horizontal,
		.stacked {
			order: -3;
		}

		.mark {
			order: -2;
		}
	}

	@media (max-width: 40rem) {
		.plan > figure {
			grid-column: 1 / -1;
		}

		:is(.horizontal, .greyscale) .plates {
			grid-template-columns: minmax(0, 1fr);
		}

		.small .paper {
			height: 13rem;
			padding-bottom: 3rem;
		}

		.stacked :is(.paper, .ink) {
			height: 12rem;
			padding: 1.25rem;
		}
	}
</style>
