<script lang="ts">
	import Meta from '#lib/components/Meta.svelte';
	import { generated } from '#lib/generated.ts';
	import { typo } from '#lib/i18n.ts';
	import { EXTRAS, SOURCE_WIDTH, TOUR, type Shot, type TourTheme, type Variants } from '#lib/screens.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const text = $derived(data.tour);
	const lang = $derived(data.lang);

	const srcset = (shot: Shot) => shot.files.map(({ width, file }) => `${generated(file)} ${width}w`).join(', ');
	const plain = (variants: Variants): Shot | undefined => variants.light ?? variants.dark;
	const other = (variants: Variants, theme: TourTheme): Shot | undefined => variants[theme] ?? plain(variants);
	const sizes = `(min-width: 72rem) ${SOURCE_WIDTH}px, 100vw`;
</script>

<Meta title={text.title} description={text.description} />

<div class="page tour">
	<h1>{typo(text.heading, lang)}</h1>
	<p class="lead">{typo(text.lead, lang)}</p>

	{#each TOUR as id (id)}
		{@const words = text.pages[id]}
		{@const shots = data.shots[id]}
		<section aria-labelledby={id}>
			<h2 {id}>{typo(words.title, lang)}</h2>
			<p class="caption">{typo(words.text, lang)}</p>
			{#each [{ kind: 'simple', variants: shots?.simple, title: text.simple }, { kind: 'advanced', variants: shots?.advanced, title: text.advanced }] as { kind, variants, title } (kind)}
				{@const light = variants && plain(variants)}
				{#if variants && light}
					{@const dark = other(variants, 'dark')}
					<figure>
						{#if kind === 'advanced'}
							<figcaption>
								<h3>{typo(title, lang)}</h3>
								<p>{typo(text.advancedNote, lang)}</p>
							</figcaption>
						{/if}
						<picture>
							{#if dark}<source media="(prefers-color-scheme: dark)" srcset={srcset(dark)} {sizes} />{/if}
							<img src={generated(light.files[0]?.file ?? '')} srcset={srcset(other(variants, 'light') ?? light)} {sizes} alt={typo(kind === 'advanced' ? `${title}. ${words.alt}` : words.alt, lang)} width={light.width} height={light.height} loading="lazy" decoding="async" />
						</picture>
					</figure>
				{/if}
			{/each}
			{#each EXTRAS[id as keyof typeof EXTRAS] ?? [] as extra (extra.id)}
				{@const variants = shots?.more?.[extra.id]}
				{@const light = variants && plain(variants)}
				{#if variants && light}
					{@const dark = other(variants, 'dark')}
					{@const more = text.extras[extra.id]}
					<figure>
						<figcaption>
							<h3>{typo(more.title, lang)}</h3>
							<p>{typo(more.text, lang)}</p>
						</figcaption>
						<picture>
							{#if dark}<source media="(prefers-color-scheme: dark)" srcset={srcset(dark)} {sizes} />{/if}
							<img src={generated(light.files[0]?.file ?? '')} srcset={srcset(other(variants, 'light') ?? light)} {sizes} alt={typo(more.alt, lang)} width={light.width} height={light.height} loading="lazy" decoding="async" />
						</picture>
					</figure>
				{/if}
			{/each}
		</section>
	{/each}
</div>

<style>
	section {
		margin-top: 4.5rem;
	}

	h2 {
		margin-bottom: 0.75rem;
	}

	.caption {
		max-width: 38em;
		color: var(--ink-2);
		font-size: 1.125rem;
	}

	figure {
		margin: 1.75rem 0 0;
	}

	figcaption h3 {
		font-size: 1.125rem;
	}

	figcaption p {
		max-width: 38em;
		margin-top: 0.25rem;
		margin-bottom: 0.875rem;
		color: var(--ink-2);
		font-size: 1rem;
	}

	img {
		display: block;
		width: 100%;
		max-width: 80rem;
		height: auto;
		border: 1px solid var(--line);
		border-radius: 14px;
	}
</style>
