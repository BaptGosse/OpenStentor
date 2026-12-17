<script lang="ts">
	import { pathOf } from '#lib/lang/links.ts';
	import { needed } from '#lib/lang/needed.ts';
	import { href } from '#lib/lang/resolve.ts';
	import { typo } from '#lib/i18n.ts';
	import { page } from '$app/state';

	let { lang }: { lang: string } = $props();

	const text = $derived(needed(page.data.download).compatible);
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
	<p class="links"><a href={href(pathOf('features', lang, page.data.offered))}>{text.features}</a> <a href={href(pathOf('tests', lang, page.data.offered))}>{text.tests}</a></p>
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
		table,
		tbody,
		tr {
			display: block;
		}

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
