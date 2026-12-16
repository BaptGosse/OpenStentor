<script lang="ts">
	import '../app.css';
	import type { Snippet } from 'svelte';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { fileUrl, REPOSITORY_URL } from '#lib/config.ts';

	let { children }: { children: Snippet } = $props();

	const links = [
		{ href: resolve('/features'), label: 'Features', colour: 'var(--pink)' },
		{ href: resolve('/docs'), label: 'Docs', colour: 'var(--teal)' },
		{ href: resolve('/downloads'), label: 'Downloads', colour: 'var(--periwinkle)' },
		{ href: resolve('/tests'), label: 'Tests', colour: 'var(--mint)' }
	];
	const isCurrent = (href: string) => page.url.pathname.startsWith(href.replace(/\/$/, ''));
</script>

<svelte:head>
	<link rel="icon" href={resolve('/icon.svg')} type="image/svg+xml" />
</svelte:head>

<a class="skip" href="#content">Skip to the content</a>

<header>
	<a class="home" href={resolve('/')}>
		<img src={resolve('/icon.svg')} alt="" width="28" height="28" />
		OpenCaster
	</a>
	<nav aria-label="Main">
		{#each links as link (link.href)}
			<a href={link.href} aria-current={isCurrent(link.href) ? 'page' : undefined} style:--colour={link.colour}>{link.label}</a>
		{/each}
		<a href={REPOSITORY_URL}>Source</a>
	</nav>
</header>

<main id="content" tabindex="-1">
	{@render children()}
</main>

<footer>
	<p>
		OpenCaster is unofficial. It is not affiliated with, endorsed by or supported by RØDE Microphones. RØDE and RØDECaster are
		trademarks of their respective owner.
	</p>
	<p>
		Free software under the <a href={fileUrl('LICENSE')}>Mozilla Public License 2.0</a>. The name and the logo are
		<a href={fileUrl('TRADEMARKS.md')}>reserved</a>. The interface is made with <a href="https://slint.dev">Slint</a>.
	</p>
</footer>

<style>
	.skip {
		position: absolute;
		left: var(--gutter);
		top: -4rem;
		z-index: 2;
		padding: 0.5rem 1rem;
		background: var(--ink);
		color: var(--ground);
	}

	.skip:focus {
		top: 0.5rem;
	}

	header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 0 2rem;
		padding-inline: var(--gutter);
	}

	.home {
		display: flex;
		align-items: center;
		gap: 0.625rem;
		padding-block: 0.875rem;
		font-size: 1.125rem;
		font-weight: 600;
		letter-spacing: -0.01em;
		text-decoration: none;
	}

	nav {
		display: flex;
		gap: clamp(0.875rem, 2.5vw, 1.75rem);
	}

	nav a {
		padding-block: 0.875rem 0.625rem;
		border-bottom: 4px solid transparent;
		text-decoration: none;
	}

	nav a:hover {
		text-decoration: underline;
	}

	nav a[aria-current] {
		border-color: var(--colour);
		font-weight: 600;
	}

	main:focus {
		outline: none;
	}

	footer {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr));
		gap: 1rem 3rem;
		padding: 2rem var(--gutter) 3rem;
		border-top: 1px solid var(--line);
		font-size: 0.9375rem;
		color: var(--ink-2);
	}

	@media (max-width: 46rem) {
		header {
			padding-top: 0.25rem;
		}

		.home {
			padding-block: 0.5rem 0;
			width: 100%;
		}

		nav {
			width: 100%;
			justify-content: space-between;
			font-size: 1rem;
		}
	}
</style>
