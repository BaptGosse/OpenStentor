<script lang="ts">
	import { page } from '$app/state';
	import { switchTo } from '#lib/lang/switch.ts';
	import { language, LANGUAGES } from '#lib/lang/languages.ts';
	import { homePath } from '#lib/lang/paths.ts';
	import { href } from '#lib/lang/resolve.ts';
	import Flag from './Flag.svelte';

	let { label }: { label: string } = $props();

	const id = $props.id();
	const current = $derived(language(page.data.lang));
	const items = $derived(
		LANGUAGES.filter(({ code }) => page.data.live.includes(code)).map((entry) => ({ ...entry, to: href(page.data.alternates?.[entry.code] ?? homePath(entry.code)) }))
	);

	let list: HTMLElement | undefined = $state();

	const opened = (event: ToggleEvent) => {
		if (event.newState === 'open') list?.querySelector<HTMLElement>('[aria-current]')?.focus();
	};

	/** Up and down walk the list, Home and End go to its ends. */
	const walk = (event: KeyboardEvent) => {
		const links = [...(list?.querySelectorAll<HTMLElement>('a') ?? [])];
		const at = links.indexOf(document.activeElement as HTMLElement);
		const target = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: links.length - 1 }[event.key];
		if (target === undefined) return;
		event.preventDefault();
		links[(target + links.length) % links.length]?.focus();
	};
</script>

{#if items.length > 1}
	<div class="menu">
		<button type="button" popovertarget={id} aria-haspopup="true">
			<Flag name={current.flag} />
			<span class="name"><span class="visually-hidden">{label}: </span>{current.name}</span>
			<svg viewBox="0 0 16 16" width="13" height="13" aria-hidden="true"><path d="M3 6l5 5 5-5" /></svg>
		</button>
		<div {id} popover="auto" role="presentation" bind:this={list} ontoggle={opened} onkeydown={walk}>
			<ul aria-label={label}>
				{#each items as item (item.code)}
					<li>
						<a
							href={item.to}
							lang={item.tag}
							hreflang={item.tag}
							aria-current={item.code === current.code ? 'true' : undefined}
							data-sveltekit-reload
							onclick={(event) => switchTo(item.code, event)}
						>
							<Flag name={item.flag} /><span>{item.name}</span>
						</a>
					</li>
				{/each}
			</ul>
		</div>
	</div>
{/if}

<style>
	.menu {
		position: relative;
	}

	button {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		min-height: 2.5rem;
		padding: 0 0.625rem;
		border: 0;
		border-radius: 99px;
		background: transparent;
		color: var(--ink-2);
		font-size: 0.9375rem;
		white-space: nowrap;
	}

	button:hover,
	button:has(~ :popover-open) {
		background: var(--mist);
		color: var(--ink);
	}

	svg {
		fill: none;
		stroke: currentColor;
		stroke-width: 1.8;
		stroke-linecap: round;
		stroke-linejoin: round;
	}

	[popover] {
		position: fixed;
		inset: auto;
		top: calc(var(--bar) - 0.25rem);
		right: max(var(--gutter), env(safe-area-inset-right));
		width: min(18rem, calc(100vw - 2 * var(--gutter)));
		max-height: calc(100dvh - var(--bar) - 1rem);
		margin: 0;
		padding: 0.375rem;
		overflow-y: auto;
		border: 1px solid var(--line);
		border-radius: 14px;
		background: var(--ground);
		color: var(--ink);
	}

	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	a {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		min-height: 2.75rem;
		padding: 0 0.75rem;
		border-radius: 10px;
		color: var(--ink);
		font-size: 1rem;
		text-decoration: none;
	}

	a:hover {
		background: var(--mist);
	}

	a[aria-current] {
		background: var(--raised);
		font-weight: 600;
	}

	@media (max-width: 54rem) {
		button {
			gap: 0.375rem;
			padding-inline: 0.5rem;
		}

		svg {
			display: none;
		}
	}

	@media (max-width: 26rem) {
		button {
			padding-inline: 0.25rem;
			font-size: 0.875rem;
		}
	}

	/* With letters twice as large on a small phone, the flag alone. The name stays for screen readers, and in the list. */
	@media (max-width: 16rem) {
		button {
			justify-content: center;
			width: 44px;
			min-height: 44px;
		}

		.name {
			position: absolute;
			width: 1px;
			height: 1px;
			overflow: hidden;
			clip-path: inset(50%);
		}
	}
</style>
