<script lang="ts">
	import type { Snippet } from 'svelte';
	import { pieces } from '#lib/lang/segment.ts';

	interface Props {
		above: string;
		title: string;
		text: string;
		level: 1 | 2;
		id: string;
		/** How each letter comes: with its weight, like a level, or with its light alone. */
		gesture: 'level' | 'press' | 'light';
		children?: Snippet;
	}

	let { above, title, text, level, id, gesture, children }: Props = $props();

	const lines = $derived(title.split('\n').map((line) => pieces(line)));
</script>

<div class="words">
	{#if above}<p class="above">{above}</p>{/if}
	<svelte:element this={`h${level}`} {id} class={gesture}>
		<span class="visually-hidden">{title.replace('\n', ' ')}</span>
		<span aria-hidden="true">
			{#each lines as words, line (line)}
				{#if line}<br />{/if}
				{#each words as word, index (index)}{#if index}{' '}{/if}<span class="word" data-word={word}>{#each word as letter, place (place)}<span class="letter">{letter}</span>{/each}</span>{/each}
			{/each}
		</span>
	</svelte:element>
	{#if text}<p class="text">{text}</p>{/if}
	{@render children?.()}
</div>

<style>
	.words {
		display: grid;
		justify-items: center;
		width: 100%;
		padding-inline: var(--gutter);
		text-align: center;
	}

	.above {
		font-size: clamp(1.125rem, 0.9rem + 0.9vw, 1.625rem);
		font-weight: 700;
		letter-spacing: -0.01em;
		text-wrap: balance;
	}

	h1,
	h2 {
		max-width: 16em;
		margin-top: 0.1em;
		font-size: clamp(2.75rem, 1rem + 5.6vw, 6.25rem);
		line-height: var(--os-font-leading-headline);
		letter-spacing: var(--os-font-tracking-headline);
	}

	.word {
		display: inline-block;
	}

	.letter {
		opacity: var(--k, 1);
	}

	.level .letter {
		font-weight: calc(300 + 400 * var(--k, 1));
		opacity: calc(0.12 + 0.88 * var(--k, 1));
	}

	.text {
		max-width: 60ch;
		margin-top: 1.125rem;
		color: var(--quiet);
		font-size: clamp(1.125rem, 0.95rem + 0.6vw, 1.5rem);
		line-height: 1.36;
		letter-spacing: -0.005em;
		opacity: var(--text, 1);
		text-wrap: balance;
	}

	@media (max-width: 44rem) {
		/* As wide as in its final weight, so that no word changes line while its letters grow. */
		.level .word {
			vertical-align: top;
		}

		.level .word::after {
			content: attr(data-word);
			display: block;
			height: 0;
			overflow: hidden;
			visibility: hidden;
		}

		h1,
		h2 {
			font-size: clamp(2rem, min(11.4vw, 5.8svh), 4.25rem);
			text-wrap: balance;
		}

		.above {
			font-size: 1.0625rem;
		}

		.text {
			margin-top: 0.75rem;
			font-size: clamp(1rem, min(4.5vw, 2.2svh), 1.25rem);
			line-height: 1.4;
		}
	}
</style>
