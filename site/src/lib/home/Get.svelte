<script lang="ts">
	import { formatSize } from '#lib/format.ts';
	import type { Lang } from './copy.ts';
	import { DOWNLOAD } from './download.ts';
	import type { Machine } from './machine.svelte.ts';

	let { machine, lang, large = false }: { machine: Machine; lang: Lang; large?: boolean } = $props();

	const text = $derived(DOWNLOAD[lang]);
	const { system, family } = $derived(machine.choice);
	const name = $derived(system === 'linux' ? (machine.sure && family !== 'other' ? text.families[family].split(',')[0] : 'Linux') : text.systems[system]);
	const direct = $derived(machine.sure ? machine.file : null);
	const detail = $derived(direct ? [system === 'macos' ? '' : text.processors[machine.choice.processor], formatSize(direct.size, lang)].filter(Boolean).join(', ') : '');
</script>

{#if !machine.release}
	<a class={['action', large && 'large']} href="#downloads">{text.button.soon}</a>
{:else if direct}
	<a class={['action', large && 'large']} href={direct.url} rel="external" onclick={() => setTimeout(() => document.getElementById('next')?.scrollIntoView(), 400)}>{text.button.file(name ?? '')}</a>
	{#if large}<p>{detail}</p>{/if}
{:else}
	<a class={['action', large && 'large']} href="#downloads">{machine.file || !machine.sure ? text.button.file(name ?? '') : text.button.plain}</a>
{/if}

<style>
	p {
		margin-top: 0.75rem;
		color: var(--ink-2);
		font-size: 0.9375rem;
	}
</style>
