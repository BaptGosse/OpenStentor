<script lang="ts">
	import { page } from '$app/state';
	import { NAME } from '#lib/brand.ts';
	import Flag from '#lib/components/Flag.svelte';
	import Inline from '#lib/guides/Inline.svelte';
	import { switchTo } from '#lib/lang/switch.ts';
	import { DEFAULT, LANGUAGES } from '#lib/lang/languages.ts';
	import { href } from '#lib/lang/resolve.ts';
	import { typo } from '#lib/i18n.ts';

	type Reader = NonNullable<typeof page.data.missing>[string];
	const readers = $derived(Object.entries(page.data.missing ?? {}) as [string, Reader][]);
	const shown = (code: string) => `html[data-reader="${code}"] .miss[data-code="${code}"]`;
	const rules = $derived(
		`.miss{display:none}html:not([data-reader]) .miss[data-code="${DEFAULT}"],${readers.map(([code]) => shown(code)).join(',')}{display:block}`
	);
	const flags = Object.fromEntries(LANGUAGES.map((entry) => [entry.code, entry.flag]));
</script>

<svelte:head>
	<title>{page.data.chrome.errors.missing.seo} | {NAME}</title>
	<meta name="robots" content="noindex" />
	<!-- eslint-disable-next-line svelte/no-at-html-tags -- built here from the list of languages -->
	{@html `<style>${rules}</style>`}
</svelte:head>

{#each readers as [code, reader] (code)}
	<div class="miss" lang={reader.tag} data-code={code} data-title={`${reader.errors.missing.seo} | ${NAME}`}>
		<header>
			<a class="home" href={href(reader.home)}><img src={href('/icon.svg')} alt="" width="26" height="26" /><span>{NAME}</span></a>
		</header>
		<main class="page">
			<h1>{reader.errors.missing.title}</h1>
			<p class="lead"><Inline text={reader.errors.missing.text} lang={code} offered={reader.offered} /></p>
			<p><a href={href(reader.home)}>{reader.errors.home}</a></p>
		</main>
		<footer>
			<p>{typo(reader.legal, code)}</p>
			<ul>
				{#each readers as [other, own] (other)}
					<li>
						<a href={href(own.home)} lang={own.tag} hreflang={own.tag} data-sveltekit-reload onclick={(event) => switchTo(other, event)}><Flag name={flags[other]} />{own.name}</a>
					</li>
				{/each}
			</ul>
		</footer>
	</div>
{/each}

<style>
	header {
		display: flex;
		align-items: center;
		height: var(--bar);
		padding-inline: max(var(--gutter), (100% - var(--wide)) / 2);
	}

	.home {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		color: var(--ink);
		font-size: 1.1875rem;
		font-weight: 700;
		text-decoration: none;
	}

	footer {
		display: grid;
		gap: 1.125rem;
		padding: 3.5rem max(var(--gutter), (100% - var(--wide)) / 2) 4rem;
		background: var(--mist);
		color: var(--ink-2);
		font-size: 0.875rem;
	}

	footer p {
		max-width: 78ch;
	}

	footer a {
		color: inherit;
	}

	ul {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem 1.25rem;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li a {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		min-height: 2rem;
	}
</style>
