<script lang="ts" module>
	import mark from '../../../../assets/logo/openstentor-mark.svg?raw';

	const picture = (svg: string) => `data:image/svg+xml,${encodeURIComponent(svg)}`;
	/** The outer radius of the knob, in units of the logo: the free space around it. */
	const RADIUS = (([radius = 0, edge = 0]) => radius + edge / 2)(/<circle [^>]*r="(\d+)"[^>]*stroke-width="(\d+)"/.exec(mark)?.slice(1).map(Number) ?? []);
	const [WIDE, HIGH] = [2603, 512];

	const ray = (degrees: number, from: number, to: number) => {
		const [x, y] = [Math.cos((degrees * Math.PI) / 180), Math.sin((degrees * Math.PI) / 180)];
		return `M${256 + from * x} ${256 + from * y}L${256 + to * x} ${256 + to * y}`;
	};
	const bar = (path: string, colour: string) => `<path d="${path}" stroke="${colour}" stroke-width="38" stroke-linecap="round"/>`;
	/** What not to do, made from the mark itself. */
	const recoloured = picture(mark.replace(/stroke="#(?!fff)\w+" stroke-width="38"/g, 'stroke="#10c4b0" stroke-width="38"').replace('fill="#17171b" stroke="#4b4b54"', 'fill="#ec2d9c" stroke="#ec2d9c"'));
	const closed = picture(mark.replace('<circle', `${bar(ray(-58, 146, 216), '#ff5240')}${bar(ray(-32, 146, 206), '#ff8a1f')}<circle`));
</script>

<script lang="ts">
	import type { BrandCopy } from '#lib/lang/types.ts';
	import { generated } from '#lib/generated.ts';
	import { typo } from '#lib/i18n.ts';
	import { FOLDER, svgName } from './kit.ts';

	let { text, lang }: { text: BrandCopy['rules']; lang: string } = $props();

	const file = (name: string) => generated(`${FOLDER}/${name}`);
	const official = file(svgName('mark'));
	const light = file(svgName('horizontal-light-background'));
	const dark = file(svgName('horizontal-dark-background'));
	const MISTAKES = [
		{ id: 'recolour', src: recoloured },
		{ id: 'tilt', src: official },
		{ id: 'stretch', src: official },
		{ id: 'shadow', src: official },
		{ id: 'close', src: closed },
		{ id: 'busy', src: official }
	] as const;
	const SIZES = [
		{ name: 'mark-small', size: 16 },
		{ name: 'mark-small', size: 32 },
		{ name: 'mark', size: 48 },
		{ name: 'mark', size: 96 }
	] as const;
</script>

<section aria-labelledby="rules">
	<h2 id="rules">{typo(text.title, lang)}</h2>

	<div class="space">
		<div class="room" style:--radius={RADIUS / (WIDE + 2 * RADIUS)}>
			<svg viewBox={`${-RADIUS} ${-RADIUS} ${WIDE + 2 * RADIUS} ${HIGH + 2 * RADIUS}`} aria-hidden="true">
				<rect x={-RADIUS + 2} y={-RADIUS + 2} width={WIDE + 2 * RADIUS - 4} height={HIGH + 2 * RADIUS - 4} />
				<rect x="0" y="0" width={WIDE} height={HIGH} />
				<!-- Half a knob in each margin: its radius is the margin. -->
				<path d={`M0 ${HIGH / 2 - RADIUS}A${RADIUS} ${RADIUS} 0 0 0 0 ${HIGH / 2 + RADIUS}Z`} />
				<path d={`M${WIDE} ${HIGH / 2 - RADIUS}A${RADIUS} ${RADIUS} 0 0 1 ${WIDE} ${HIGH / 2 + RADIUS}Z`} />
				<path d={`M${WIDE / 2 - RADIUS} 0A${RADIUS} ${RADIUS} 0 0 1 ${WIDE / 2 + RADIUS} 0Z`} />
				<path d={`M${WIDE / 2 - RADIUS} ${HIGH}A${RADIUS} ${RADIUS} 0 0 0 ${WIDE / 2 + RADIUS} ${HIGH}Z`} />
			</svg>
			<img class="day" src={light} alt="" width={WIDE} height={HIGH} loading="lazy" />
			<img class="night" src={dark} alt="" width={WIDE} height={HIGH} loading="lazy" />
		</div>
		<h3>{typo(text.space.title, lang)}</h3>
		<p>{typo(text.space.text, lang)}</p>
	</div>

	<div class="pair">
		<div>
			<div class="sizes">
				<span class="day"><img src={light} alt="" width="120" height="24" loading="lazy" />{typo('120 px', lang)}</span>
				<span class="night"><img src={dark} alt="" width="120" height="24" loading="lazy" />{typo('120 px', lang)}</span>
				{#each SIZES as { name, size } (size)}<span class={`px-${size}`}><img src={file(svgName(name))} alt="" width={size} height={size} loading="lazy" />{typo(`${size} px`, lang)}</span>{/each}
			</div>
			<h3>{typo(text.size.title, lang)}</h3>
			<p>{typo(text.size.text, lang)}</p>
		</div>
		<div>
			<p class="name" lang="en" aria-hidden="true">Open<span>Stentor</span></p>
			<h3>{typo(text.name.title, lang)}</h3>
			<p>{typo(text.name.text, lang)}</p>
		</div>
	</div>

	<h3 class="never">{typo(text.never.title, lang)}</h3>
	<ul>
		{#each MISTAKES as { id, src } (id)}
			<li class={id}>
				<span class="frame"><img {src} alt="" width="512" height="512" loading="lazy" /></span>
				<span class="what"><svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M2 2 10 10M10 2 2 10" /></svg>{typo(text.never.items[id], lang)}</span>
			</li>
		{/each}
	</ul>
</section>

<style>
	section {
		padding: clamp(4.5rem, 10vw, 8rem) max(var(--gutter), (100% - var(--wide)) / 2);
	}

	h2 {
		font-size: clamp(2.25rem, 1.4rem + 3.4vw, 4.5rem);
		line-height: 1.02;
		letter-spacing: var(--os-font-tracking-headline);
	}

	h3 {
		margin-top: 1.5rem;
	}

	h3 + p {
		margin-top: 0.375rem;
		color: var(--ink-2);
	}

	.day {
		display: var(--day, block) var(--night, none);
	}

	.night {
		display: var(--day, none) var(--night, block);
	}

	.space {
		margin-top: 3rem;
	}

	.room {
		position: relative;
	}

	.room svg {
		display: block;
		overflow: visible;
		width: 100%;
		height: auto;
	}

	.room img {
		position: absolute;
		left: calc(var(--radius) * 100%);
		top: 50%;
		width: calc(100% - 2 * var(--radius) * 100%);
		translate: 0 -50%;
	}

	rect {
		fill: none;
		stroke: var(--edge);
		stroke-width: 1px;
		vector-effect: non-scaling-stroke;
	}

	rect + rect {
		stroke-dasharray: 4 4;
	}

	.room path {
		fill: var(--raised);
	}

	.pair {
		display: grid;
		grid-template-columns: 1.2fr 1fr;
		gap: 3rem clamp(2rem, 5vw, 5rem);
		margin-top: clamp(3.5rem, 7vw, 5.5rem);
	}

	.sizes {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-end;
		gap: 1.25rem 2rem;
		min-height: 7.5rem;
		font-size: 0.875rem;
		color: var(--ink-2);
	}

	.sizes img {
		max-width: none;
		margin-bottom: 0.625rem;
	}

	.name {
		display: flex;
		align-items: flex-end;
		min-height: 7.5rem;
		font-size: clamp(2.75rem, 1.6rem + 3.2vw, 4.25rem);
		font-weight: 700;
		letter-spacing: -0.03em;
		line-height: 1;
		color: var(--ink);
	}

	.never {
		margin-top: clamp(4rem, 8vw, 6.5rem);
		font-size: clamp(1.625rem, 1.3rem + 1.2vw, 2.25rem);
	}

	ul {
		display: grid;
		grid-template-columns: repeat(6, minmax(0, 1fr));
		gap: 2rem clamp(1rem, 2.2vw, 2rem);
		margin: 2rem 0 0;
		padding: 0;
		list-style: none;
	}

	.frame {
		display: grid;
		place-items: center;
		aspect-ratio: 1;
		padding: 14%;
	}

	.what {
		display: flex;
		align-items: baseline;
		gap: 0.5rem;
		margin-top: 0.5rem;
		font-size: 0.9375rem;
		line-height: 1.35;
	}

	.what svg {
		flex: none;
		fill: none;
		stroke: var(--failed);
		stroke-width: 2;
		stroke-linecap: round;
	}

	.tilt img {
		rotate: 28deg;
	}

	.stretch img {
		scale: 1.3 0.7;
	}

	.shadow img {
		filter: drop-shadow(8px 12px 7px #0007);
	}

	/* A shadow does not show on ink. */
	.shadow .frame {
		background: light-dark(transparent, #f5f5f7);
	}

	.busy .frame {
		background: repeating-linear-gradient(60deg, #22c55e 0 9%, #ffb300 9% 18%, #1f7bff 18% 27%);
	}

	@media (max-width: 58rem) {
		ul {
			grid-template-columns: repeat(3, minmax(0, 1fr));
		}

		.pair {
			grid-template-columns: minmax(0, 1fr);
		}

		.sizes,
		.name {
			min-height: 0;
		}
	}

	@media (max-width: 34rem) {
		.sizes {
			column-gap: 0.875rem;
		}

		.px-48 {
			display: none;
		}

		ul {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}
</style>
