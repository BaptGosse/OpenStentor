<script lang="ts">
	import { THEMES, type Theme } from '#lib/theme.ts';
	import { theme } from '#lib/theme.svelte.ts';

	let { label, names }: { label: string; names: Record<Theme, string> } = $props();

	const id = $props.id();
	let list: HTMLElement | undefined = $state();

	const opened = (event: ToggleEvent) => {
		if (event.newState === 'open') list?.querySelector<HTMLElement>(':checked')?.focus();
	};
	/** A pointer chooses once. The arrows try each theme on, and the list stays open until Enter or Escape. */
	const chosen = (event: MouseEvent) => event.detail > 0 && list?.hidePopover();
	const entered = (event: KeyboardEvent) => {
		if (event.key !== 'Enter') return;
		/* The focus goes back to the button: the same key would open the list again. */
		event.preventDefault();
		list?.hidePopover();
	};
</script>

{#snippet icon(name: Theme)}
	<svg class={['icon', name]} viewBox="0 0 20 20" width="20" height="20" aria-hidden="true">
		{#if name === 'system'}
			<circle cx="10" cy="10" r="7" /><path class="full" d="M10 3a7 7 0 0 1 0 14z" />
		{:else if name === 'light'}
			<circle cx="10" cy="10" r="3.500" /><path d="M10 1.750v1.500M10 16.750v1.500M1.750 10h1.500M16.750 10h1.500M4.170 4.170l1.060 1.060M14.770 14.770l1.060 1.060M4.170 15.830l1.060-1.060M14.770 5.230l1.060-1.060" />
		{:else}
			<path d="M16.750 11.900A7.250 7.250 0 0 1 8.100 3.250a7.250 7.250 0 1 0 8.650 8.650z" />
		{/if}
	</svg>
{/snippet}

<div class="menu">
	<button type="button" popovertarget={id} title={`${label}: ${names[theme.choice]}`}>
		{#each THEMES as name (name)}{@render icon(name)}{/each}
		<span class="visually-hidden">{label}: </span><span class="name">{#each THEMES as name (name)}<span class={['word', name]}>{names[name]}</span>{/each}</span>
		<svg class="more" viewBox="0 0 16 16" width="13" height="13" aria-hidden="true"><path d="M3 6l5 5 5-5" /></svg>
	</button>
	<div {id} popover="auto" bind:this={list} ontoggle={opened}>
		<fieldset>
			<legend>{label}</legend>
			{#each THEMES as name (name)}
				<!-- The keyboard has its own way, on the radio button. -->
				<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
				<label onclick={chosen}>
					<input type="radio" name={id} value={name} bind:group={theme.choice} onkeydown={entered} />
					{@render icon(name)}<span>{names[name]}</span>
				</label>
			{/each}
		</fieldset>
	</div>
</div>

<style>
	.menu {
		position: relative;
	}

	/* Without scripts nothing can be chosen: the page follows the computer. */
	@media (scripting: none) {
		.menu {
			display: none;
		}
	}

	button {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 0.375rem;
		min-width: 2.5rem;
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
		flex: none;
		fill: none;
		stroke: currentColor;
		stroke-width: 1.6;
		stroke-linecap: round;
		stroke-linejoin: round;
	}

	.more {
		stroke-width: 1.8;
	}

	.full {
		fill: currentColor;
	}

	/* The choice is on the page before the scripts are: the style sheet picks the drawing and the word. */
	button :is(.icon, .word):not(.system),
	:global([data-theme]) button :is(.icon, .word).system {
		display: none;
	}

	:global([data-theme='light']) button :is(.icon, .word).light,
	:global([data-theme='dark']) button :is(.icon, .word).dark {
		display: block;
	}

	[popover] {
		position: fixed;
		inset: auto;
		top: calc(var(--bar) - 0.25rem);
		right: max(var(--gutter), env(safe-area-inset-right));
		width: min(14rem, calc(100vw - 2 * var(--gutter)));
		max-height: calc(100dvh - var(--bar) - 1rem);
		margin: 0;
		padding: 0.375rem;
		overflow-y: auto;
		border: 1px solid var(--line);
		border-radius: 14px;
		background: var(--ground);
		color: var(--ink);
	}

	fieldset {
		min-width: 0;
		margin: 0;
		padding: 0;
		border: 0;
	}

	legend {
		padding: 0.5rem 0.75rem 0.375rem;
		color: var(--ink-2);
		font-size: 0.875rem;
		font-weight: 600;
	}

	label {
		position: relative;
		display: flex;
		align-items: center;
		gap: 0.75rem;
		min-height: 2.75rem;
		padding: 0 0.75rem;
		border-radius: 10px;
		font-size: 1rem;
		cursor: pointer;
	}

	label:hover {
		background: var(--mist);
	}

	label:has(:checked) {
		background: var(--raised);
		font-weight: 600;
	}

	label:has(:focus-visible) {
		outline: 3px solid var(--link);
		outline-offset: -3px;
	}

	input {
		position: absolute;
		inset: 0;
		margin: 0;
		opacity: 0;
		cursor: pointer;
	}

	/* Where the bar is short of room, the drawing alone. Its word stays in the tooltip, for screen readers and in the list. */
	@media (max-width: 64rem) {
		.name {
			position: absolute;
			width: 1px;
			height: 1px;
			overflow: hidden;
			clip-path: inset(50%);
		}
	}

	@media (max-width: 54rem) {
		button {
			padding-inline: 0.375rem;
		}

		.more {
			display: none;
		}
	}

	@media (max-width: 16rem) {
		button {
			min-width: 44px;
			min-height: 44px;
			padding: 0;
		}
	}
</style>
