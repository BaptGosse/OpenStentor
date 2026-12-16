<script lang="ts">
	import type { Attachment } from 'svelte/attachments';
	import { resolve } from '$app/paths';
	import Desk from '#lib/components/Desk.svelte';
	import Meta from '#lib/components/Meta.svelte';
	import QuickInstall from '#lib/components/QuickInstall.svelte';
	import type { Part } from '#lib/desk.ts';
	import { generated } from '#lib/generated.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const PARAMETER = 'usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400';

	let lit = $state<Part | null>(null);

	/** Lights a part of the desk while its explanation crosses the reading line. */
	function explains(part: Part | null): Attachment<HTMLElement> {
		return (node) => {
			const observer = new IntersectionObserver(([entry]) => entry?.isIntersecting && (lit = part), { rootMargin: '-64% 0px -35% 0px' });
			observer.observe(node);
			return () => observer.disconnect();
		};
	}
</script>

<Meta title="OpenCaster" description="OpenCaster is an unofficial, open-source desktop application for Linux that shows and sets up a RØDECaster Pro II." />

<div class="table">
	<div class="text">
		<div class="label" {@attach explains(null)}>
			<h1>OpenCaster</h1>
			<p class="what">A native desktop application for Linux that shows and sets up a RØDECaster Pro II.</p>
			<QuickInstall options={data.install} />
			<p class="small">
				Unofficial and open source.
				{#if data.released}Version {data.released}.{:else}There is no package yet: this builds it from source, with Rust 1.92 or later.{/if}
				Try it without a console with <code>opencaster --demo</code>. With one, read <a href="#connect">what to do first</a>.
			</p>
		</div>

		{#each data.steps as step (step.part)}
			<section aria-labelledby={`part-${step.part}`} {@attach explains(step.part)}>
				<h2 id={`part-${step.part}`}>{step.title}</h2>
				<p>{step.text}</p>
				{#if step.image}
					{@const source = generated(`screenshots/${step.image.name}.png`)}
					<button type="button" popovertarget={`shot-${step.image.name}`} aria-label={`Enlarge the ${step.page} page`}>
						<img src={source} alt={`${step.page} page of the application`} width={step.image.width} height={step.image.height} loading="lazy" />
					</button>
					<div popover id={`shot-${step.image.name}`}>
						<img src={source} alt={`${step.page} page of the application`} width={step.image.width} height={step.image.height} loading="lazy" />
						<button type="button" popovertarget={`shot-${step.image.name}`} popovertargetaction="hide">Close</button>
					</div>
				{/if}
			</section>
		{/each}
	</div>

	<div class="object"><Desk {lit} /></div>
</div>

<div class="page after">
	<section aria-labelledby="connect">
		<h2 id="connect">Before you connect a console</h2>
		<div class="prose">
			<p>
				The console can freeze. Once a program has opened a session with it, the firmware waits for every message to be read. If
				that program closes and nothing reads any more, the faders and mute buttons stop responding until you restart the console.
			</p>
			<p>
				With this kernel parameter, Linux keeps reading when no program does. OpenCaster refuses to open the console until the
				parameter is active.
			</p>
			<pre><code>{PARAMETER}</code></pre>
			<p>On Fedora, this command adds it. Restart the computer afterwards.</p>
			<pre><code>sudo grubby --update-kernel=ALL --args="{PARAMETER}"</code></pre>
			<p>
				The <a href={resolve('/docs/[...slug]', { slug: data.installDoc })}>installation guide</a> covers GRUB, systemd-boot and the
				rule that lets your user open the console.
			</p>
		</div>
	</section>

	<section aria-labelledby="state">
		<h2 id="state">How far it has come</h2>
		<div class="prose">
			<p>
				OpenCaster has been tried on one RØDECaster Pro II, on firmware 1.7.7. Many edits have only been tried against a
				simulated console so far, and a good part of what the console can do is still missing. The
				<a href={resolve('/features')}>feature list</a> marks each of these, and the <a href={resolve('/tests')}>test page</a> shows
				which checks have been run.
			</p>
			<p>Firmware updates still go through the console itself or the official RØDECaster App.</p>
		</div>
	</section>
</div>

<style>
	.table {
		display: grid;
		grid-template-columns: minmax(19rem, 25rem) minmax(0, 1fr);
		gap: clamp(2rem, 4vw, 4.5rem);
		max-width: 108rem;
		margin-inline: auto;
		padding-inline: var(--gutter);
	}

	.object {
		position: sticky;
		top: 0;
		display: grid;
		align-content: center;
		justify-items: center;
		height: 100svh;
		margin-top: -3.75rem;
		padding-block: 3.75rem 0.5rem;
	}

	.object > :global(*) {
		width: min(100%, (100svh - 7.5rem) * 1.139);
	}

	.label {
		display: grid;
		align-content: center;
		gap: 1.25rem;
		min-height: calc(100svh - 3.75rem);
		padding-bottom: 3rem;
	}

	h1 {
		font-size: 2.25rem;
	}

	.what {
		margin-top: -0.75rem;
		font-size: 1.25rem;
		line-height: 1.4;
	}

	.small {
		font-size: 0.9375rem;
		color: var(--ink-2);
	}

	.text section {
		padding-block: 14svh;
	}

	.text h2 {
		font-size: 1.5rem;
	}

	.text section p {
		margin-top: 0.75rem;
	}

	section > button {
		display: block;
		margin-top: 1.25rem;
		padding: 0;
		border: 0;
		background: none;
		cursor: zoom-in;
	}

	section img {
		border: 1px solid var(--edge);
		border-radius: 3px;
	}

	[popover] {
		max-width: min(96vw, 80rem);
		max-height: 96vh;
		margin: auto;
		padding: 0;
		border: 0;
		background: none;
	}

	[popover]::backdrop {
		background: #000c;
	}

	[popover] button {
		position: absolute;
		right: 0.75rem;
		top: 0.75rem;
		padding: 0.375rem 1rem;
		border: 1px solid #7c7c7c;
		border-radius: 3px;
		background: #414141;
		color: #f2f2f2;
	}

	.after {
		padding-top: 2rem;
	}

	.after section {
		display: grid;
		grid-template-columns: minmax(0, 25rem) minmax(0, 1fr);
		gap: 1rem clamp(2rem, 4vw, 4.5rem);
		margin-top: 3rem;
		padding-top: 1.5rem;
		border-top: 1px solid var(--line);
	}

	.after h2 {
		font-size: 1.5rem;
	}

	.prose {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 1rem;
	}

	.prose pre {
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}

	@media (max-width: 60rem) {
		.table,
		.after section {
			grid-template-columns: minmax(0, 1fr);
		}

		.table {
			gap: 0;
		}

		.object {
			order: -1;
			z-index: 1;
			height: auto;
			margin-top: 0;
			padding-block: 0.5rem;
			background: var(--ground);
		}

		.object > :global(*) {
			width: min(100%, 50svh * 1.139);
		}

		.label {
			min-height: 0;
			gap: 0.875rem;
			padding-block: 0.5rem 2rem;
		}

		h1 {
			font-size: 1.75rem;
		}

		.what {
			margin-top: -0.5rem;
			font-size: 1.125rem;
		}

		.text section {
			padding-block: 2.5rem;
		}
	}

	@media (max-height: 34rem) {
		.object {
			position: static;
			height: auto;
		}
	}
</style>
