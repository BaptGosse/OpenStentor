<script lang="ts">
	import { isBeta } from '#lib/downloads.ts';
	import { formatSize } from '#lib/format.ts';
	import { typo } from '#lib/i18n.ts';
	import { page } from '$app/state';
	import { fill } from '#lib/lang/plural.ts';
	import { needed } from '#lib/lang/needed.ts';
	import type { Machine } from './machine.svelte.ts';

	let { machine, lang, large = false }: { machine: Machine; lang: string; large?: boolean } = $props();

	const text = $derived(needed(page.data.download));
	const { system, family } = $derived(machine.choice);
	const name = $derived(system === 'linux' ? (machine.sure && family !== 'other' ? text.families[family].split(',')[0] : 'Linux') : text.systems[system]);
	const direct = $derived(machine.sure ? machine.file : null);
	const detail = $derived(direct ? [system === 'macos' ? '' : text.processors[machine.choice.processor], formatSize(direct.size, lang)].filter(Boolean).join(', ') : '');
</script>

{#if !machine.release}
	<a class={['action', large && 'large']} href="#downloads">{text.button.soon}</a>
{:else if direct}
	<a class={['action', large && 'large']} href={direct.url} rel="external" onclick={() => setTimeout(() => document.getElementById('next')?.scrollIntoView(), 400)}>{fill(text.button.file, { name: name ?? '' })}</a>
	{#if large}<p>{detail}</p>{/if}
{:else}
	<a class={['action', large && 'large']} href="#downloads">{machine.file || !machine.sure ? fill(text.button.file, { name: name ?? '' }) : text.button.plain}</a>
{/if}
{#if machine.release && isBeta(machine.release.version)}<p class="beta">{typo(large ? text.beta : text.betaShort, lang)}</p>{/if}

<style>
	p {
		margin-top: 0.75rem;
		color: var(--ink-2);
		font-size: 0.9375rem;
	}

	.beta {
		max-width: min(21em, 100%);
		margin-inline: auto;
		font-size: clamp(0.8125rem, var(--radius, 17rem) * 0.056, 1rem);
		line-height: 1.35;
	}
</style>
