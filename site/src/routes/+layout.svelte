<script lang="ts">
	import '../app.css';
	import type { Snippet } from 'svelte';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import Motto from '#lib/components/Motto.svelte';
	import { NAME } from '#lib/brand.ts';
	import { fileUrl, REPOSITORY_URL } from '#lib/config.ts';
	import { CHROME } from '#lib/home/chrome.ts';

	let { children }: { children: Snippet } = $props();

	const lang = $derived(page.route.id?.startsWith('/fr') ? 'fr' : 'en');
	const text = $derived(CHROME[lang]);
	const home = $derived(lang === 'fr' ? resolve('/fr') : resolve('/'));
	const other = $derived(lang === 'fr' ? resolve('/') : resolve('/fr'));
	const links = $derived([
		{ href: resolve('/features'), label: text.features },
		{ href: resolve('/docs'), label: text.docs },
		{ href: resolve('/tests'), label: text.tests }
	]);
	const remember = (code: string) => {
		try {
			localStorage.setItem('site-language', code);
		} catch {
			return;
		}
	};

	$effect(() => {
		document.documentElement.lang = lang;
	});

	const isCurrent = (href: string) => page.url.pathname.startsWith(href.replace(/\/$/, ''));
</script>

<svelte:head>
	<link rel="icon" href={resolve('/icon.svg')} type="image/svg+xml" />
</svelte:head>

<a class="skip" href="#content">{text.skip}</a>

<header>
	<a class="home" href={home}><img src={resolve('/icon.svg')} alt="" width="26" height="26" />{NAME}</a>
	<nav aria-label={text.main}>
		{#each links as link (link.href)}
			<a href={link.href} aria-current={isCurrent(link.href) ? 'page' : undefined}>{link.label}</a>
		{/each}
		<a href={other} hreflang={text.otherCode} lang={text.otherCode} onclick={() => remember(text.otherCode)}>{text.other}</a>
	</nav>
	<a class="action" href={`${home}#downloads`}>{text.download}</a>
</header>

<main id="content" tabindex="-1">
	{@render children()}
</main>

<Motto motto={text.motto} story={text.story} />

<footer>
	<p class="logo"><img src={resolve('/icon.svg')} alt="" width="44" height="44" />{NAME}</p>
	<nav aria-label={text.more}>
		{#each links as link (link.href)}<a href={link.href}>{link.label}</a>{/each}
		<a href={REPOSITORY_URL}>{text.source}</a>
		<a href={other} hreflang={text.otherCode} lang={text.otherCode} onclick={() => remember(text.otherCode)}>{text.other}</a>
	</nav>
	<p>{text.legal}</p>
	<p>{text.licence[0]} <a href={fileUrl('LICENSE')}>{text.licence[1]}</a>. <a href={fileUrl('TRADEMARKS.md')}>{text.reserved}</a></p>
</footer>

<style>
	.skip {
		position: absolute;
		left: var(--gutter);
		top: -4rem;
		z-index: 12;
		padding: 0.5rem 1rem;
		border-radius: 99px;
		background: var(--ink);
		color: var(--ground);
	}

	.skip:focus {
		top: 0.5rem;
	}

	header {
		position: sticky;
		top: 0;
		z-index: 10;
		display: flex;
		align-items: center;
		gap: clamp(1rem, 2.4vw, 2rem);
		height: var(--bar);
		margin-bottom: calc(-1 * var(--bar));
		padding-inline: max(var(--gutter), (100% - var(--wide)) / 2);
		background: var(--ground);
		font-size: 0.9375rem;
	}

	header ~ main {
		padding-top: var(--bar);
	}

	.home {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-inline-end: auto;
		color: var(--ink);
		font-size: 1.1875rem;
		font-weight: 700;
		letter-spacing: -0.02em;
		text-decoration: none;
	}

	footer nav {
		flex-wrap: wrap;
	}

	nav {
		display: flex;
		gap: clamp(1rem, 2.4vw, 2rem);
	}

	nav a {
		color: var(--ink-2);
		text-decoration: none;
	}

	nav a:hover,
	nav a[aria-current] {
		color: var(--ink);
	}

	main {
		display: block;
	}

	main:focus {
		outline: none;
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

	.logo {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		margin-bottom: 0.5rem;
		color: var(--ink);
		font-size: 1.875rem;
		font-weight: 700;
		letter-spacing: -0.025em;
	}

	@media (max-width: 44rem) {
		header nav {
			display: none;
		}
	}

	@media (max-width: 22rem) {
		header {
			gap: 0.5rem;
			padding-inline: 0.875rem;
		}

		.home {
			gap: 0.375rem;
			font-size: 1.0625rem;
		}
	}
</style>
