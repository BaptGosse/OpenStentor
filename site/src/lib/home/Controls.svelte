<script lang="ts">
	import { page } from '$app/state';
	import type { DeskState } from '#lib/desk.svelte.ts';
	import { fill } from '#lib/lang/plural.ts';
	import { needed } from '#lib/lang/needed.ts';

	let { desk, label }: { desk: DeskState; label: string } = $props();

	const text = $derived(needed(page.data.copy).controls);
	let said = $state('');
</script>

<!-- The same controls as the console in the picture, for the keyboard and for screen readers. -->
<div class="controls" role="group" aria-label={label} onfocusin={(event) => (said = (event.target as HTMLElement).getAttribute('aria-label') ?? '')} onfocusout={() => (said = '')}>
	<button type="button" aria-label={text.record} aria-pressed={desk.recorder === 'recording'} onclick={() => desk.record()}></button>
	{#each desk.channels.slice(0, 6) as channel, index (channel.label)}
		<input type="range" min="0" max="100" bind:value={channel.fader} aria-label={fill(text.fader, { number: index + 1 })} />
	{/each}
	{#each desk.pads as pad, index (pad.name)}
		<button type="button" aria-label={fill(text.pad, { number: index + 1, name: pad.name })} aria-pressed={pad.name in desk.playing} onclick={() => desk.play(pad.name, pad.seconds)}></button>
	{/each}
	{#if said}<p aria-hidden="true">{said}</p>{/if}
</div>

<style>
	button,
	input {
		position: absolute;
		left: 50%;
		bottom: 1.5rem;
		width: 1px;
		height: 1px;
		margin: 0;
		padding: 0;
		border: 0;
		opacity: 0;
	}

	p {
		position: absolute;
		left: 50%;
		bottom: 1.5rem;
		translate: -50%;
		padding: 0.5rem 1.125rem;
		border-radius: 99px;
		outline: 3px solid var(--os-action);
		outline-offset: 3px;
		background: var(--os-ink);
		color: #fff;
		font-weight: 600;
	}
</style>
