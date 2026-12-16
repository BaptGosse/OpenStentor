<script lang="ts">
	import { resolve } from '$app/paths';
	import { typo } from '#lib/i18n.ts';
	import type { Lang } from './copy.ts';
	import { DOWNLOAD } from './download.ts';

	let { lang }: { lang: Lang } = $props();

	const text = $derived(DOWNLOAD[lang].compatible);
</script>

<section aria-labelledby="compatible">
	<h2 id="compatible">{text.title}</h2>
	<table>
		<tbody>
			{#each text.rows as [name, value] (name)}
				<tr><th scope="row">{name}</th><td>{typo(value, lang)}</td></tr>
			{/each}
		</tbody>
	</table>
	<p>{typo(text.state, lang)}</p>
	<p class="links"><a href={resolve('/features')}>{text.features}</a> <a href={resolve('/tests')}>{text.tests}</a></p>
</section>

<style>
	section {
		max-width: calc(50rem + 2 * var(--gutter));
		margin-inline: auto;
		padding: 0 var(--gutter) clamp(5rem, 11vw, 8.5rem);
	}

	h2 {
		text-align: center;
	}

	table {
		margin-top: 2rem;
		font-size: 1.0625rem;
	}

	th {
		width: 34%;
	}

	p {
		margin-top: 1.75rem;
		color: var(--ink-2);
	}

	.links {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem 1.75rem;
		margin-top: 1rem;
	}

	@media (max-width: 36rem) {
		th,
		td {
			display: block;
			width: auto;
			padding-inline-end: 0;
		}

		td {
			padding-top: 0;
			border-top: 0;
			color: var(--ink-2);
		}
	}
</style>
