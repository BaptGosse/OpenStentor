<script lang="ts">
	import { page } from '$app/state';
	import Choice from '#lib/components/Choice.svelte';
	import Command from '#lib/components/Command.svelte';
	import { SOURCE } from '#lib/config.ts';
	import { DISTRIBUTIONS, find, installFile, named } from '#lib/distributions.ts';
	import { archiveFor, BSDS, FAMILIES, FILELESS, isBeta, madeFor, moreFor, portableFor, setupFor, storeFor, SYSTEMS } from '#lib/downloads.ts';
	import { formatSize } from '#lib/format.ts';
	import { typo } from '#lib/i18n.ts';
	import { FLAKE, fromRepository, fromSource } from '#lib/install.ts';
	import { pathOf } from '#lib/lang/links.ts';
	import { docPath } from '#lib/lang/paths.ts';
	import { fill } from '#lib/lang/plural.ts';
	import { needed } from '#lib/lang/needed.ts';
	import { href } from '#lib/lang/resolve.ts';
	import type { Machine } from './machine.svelte.ts';

	let { machine, lang, level = 2 }: { machine: Machine; lang: string; level?: 1 | 2 } = $props();

	const text = $derived(needed(page.data.download));
	const choice = $derived(machine.choice);
	const linux = $derived(choice.system === 'linux');
	const bsd = $derived(choice.system === 'bsd');
	const processors = $derived(madeFor(choice.system, choice.family, choice.bsd));
	const name = $derived(linux ? text.families[choice.family] : bsd ? text.bsds[choice.bsd] : text.systems[choice.system]);
	const full = $derived([linux && choice.family === 'other' ? 'Linux' : name, choice.system === 'macos' ? '' : text.processors[choice.processor]].filter(Boolean).join(', '));
	const source = $derived(fromSource(choice.family, SOURCE, choice.system));
	const setup = $derived(machine.release ? setupFor(machine.release.assets, choice.system) : null);
	const portable = $derived(machine.release ? portableFor(machine.release.assets, choice) : null);
	const archive = $derived(machine.release ? archiveFor(machine.release.assets, choice) : null);
	const repository = $derived(linux && machine.file ? fromRepository(choice.family) : null);
	const all = $derived(pathOf('downloads', lang, page.data.offered));
	const store = $derived(storeFor(choice.system));
	const bsdInstall = $derived(bsd && machine.file ? (machine.file.name.endsWith('.pkg') ? `sudo pkg add ./${machine.file.name}` : `sudo tar -xzf ${machine.file.name} -C /`) : null);
	const distribution = $derived(DISTRIBUTIONS.find((d) => d.name === choice.distribution && d.family === choice.family));
	const fileless = $derived(linux && FILELESS.includes(choice.family));
	const install = $derived(linux && machine.file ? installFile(distribution ?? { family: choice.family }, machine.file.name) : null);
	const more = $derived(linux && machine.release ? moreFor(machine.release.assets, choice) : []);
	let typed = $state('');

	function look() {
		const found = find(typed);
		if (!found) return;
		choice.system = 'linux';
		choice.family = found.family;
		choice.distribution = found.name;
	}

	$effect(() => {
		if (processors.length && !processors.includes(choice.processor)) choice.processor = 'x86-64';
	});
</script>

<section class="downloads" id="downloads" aria-labelledby="downloads-title">
	<svelte:element this={`h${level}`} id="downloads-title" class="title">{typo(text.title, lang)}</svelte:element>
	<p class="lead">{typo(machine.release ? text.text : machine.state.status === 'none' ? (SOURCE.open ? text.soonText : (text.soonPrivate ?? 'The first packages are being prepared. The source code will be published with the first version.')) : text.unknownText, lang)}</p>
	{#if machine.release && isBeta(machine.release.version)}<p class="beta">{typo(text.beta, lang)}</p>{/if}

	<div class="chooser">
		<Choice titled legend={text.system} options={SYSTEMS.map((value) => ({ value, label: text.systems[value] }))} bind:value={choice.system} />
		{#if linux}
			<div class="finder">
				<label for="distribution">{text.distribution}</label>
				<input id="distribution" type="search" list="distributions" autocomplete="off" placeholder={text.distributionHint} bind:value={typed} oninput={look} onchange={look} />
				<datalist id="distributions">{#each DISTRIBUTIONS as d (d.name)}<option value={d.name}></option>{/each}</datalist>
			</div>
			<Choice titled legend={text.family} options={FAMILIES.map((value) => ({ value, label: text.families[value] }))} bind:value={choice.family} />
			<p class="names">{named(choice.family).map((d) => d.name).join(', ')}</p>
		{/if}
		{#if bsd}<Choice titled legend={text.bsd} options={BSDS.map((value) => ({ value, label: text.bsds[value] }))} bind:value={choice.bsd} />{/if}
		{#if choice.system !== 'macos'}
			<Choice titled legend={text.processor} options={processors.map((value) => ({ value, label: text.processors[value] }))} bind:value={choice.processor} />
		{/if}
	</div>

	<div class="answer" aria-live="polite">
		{#if store}<a class="action large" href={store} rel="external">{text.store}</a>{/if}
		{#if machine.file}
			<a class="action large" href={machine.file.url} rel="external">{fill(text.button.file, { name: full })}</a>
			<p class="file">{machine.file.name}, {formatSize(machine.file.size, lang)}</p>
			{#if machine.file.sha256}
				<details>
					<summary>{text.checksum}</summary>
					<code>{machine.file.sha256}</code>
				</details>
			{/if}
			{#if setup}<p class="file"><a href={setup.url} rel="external">{text.setup}</a> (.exe, {formatSize(setup.size, lang)})</p>{/if}
			{#if portable}<p class="file"><a href={portable.url} rel="external">{text.portable.exe}</a> (.exe, {formatSize(portable.size, lang)}). {typo(text.portable.exeText, lang)}</p>{/if}
			{#if archive}<p class="file"><a href={archive.url} rel="external">{text.portable.zip}</a> (.zip, {formatSize(archive.size, lang)}). {typo(text.portable.zipText, lang)}</p>{/if}
			{#if distribution?.needs}<p class="file">{fill(text.needsFrom, distribution.needs)}</p>{/if}
		{:else if !fileless}
			<p class="wait">
				{#if linux && choice.family === 'arch' && SOURCE.file('packaging/linux/arch/PKGBUILD')}<a href={SOURCE.file('packaging/linux/arch/PKGBUILD')}>{typo(text.arch, lang)}</a>{:else}{typo(fill(text.preparing, { name: full }), lang)}{/if}
			</p>
			{#if choice.system === 'macos'}<p class="file">{text.mac}</p>{/if}
		{/if}
		{#if install}
			<div class="way">
				<h3>{typo(text.install.title, lang)}</h3>
				<p>{typo(text.install.text, lang)}</p>
				<Command code={install} copy={text.copy} copied={text.copied} />
			</div>
		{/if}
		{#if fileless}
			<div class="way">
				<h3>{typo(text.nix.title, lang)}</h3>
				<p>{typo(text.nix.text, lang)}</p>
				<Command code={FLAKE} copy={text.copy} copied={text.copied} />
			</div>
		{/if}
		{#if more.length}
			<p class="file">{text.more} {#each more as file, i (file.name)}{#if i}, {/if}<a href={file.url} rel="external">{file.name}</a>{/each}</p>
		{/if}
		{#if repository}
			<div class="way">
				<h3>{typo(text.repository.title, lang)}</h3>
				<p>{typo(text.repository.text, lang)}</p>
				<Command code={repository} copy={text.copy} copied={text.copied} />
			</div>
		{/if}
		{#if bsdInstall}
			<div class="way">
				<p>{typo(text.bsdNote, lang)}</p>
				<Command code={bsdInstall} copy={text.copy} copied={text.copied} />
			</div>
		{/if}
		{#if source}
			<div class="way">
				<h3>{text.source}</h3>
				<p>{typo(text.sourceText, lang)}</p>
				<Command code={source} copy={text.copy} copied={text.copied} />
			</div>
		{/if}
		<noscript><p><a href={href(all)}>{text.needsScript}</a></p></noscript>
	</div>

	{#if linux}
		<div class="next" id="next">
			<h3>{text.next}</h3>
			<ol>
				{#each text.steps as step (step.title)}
					<li>
						<strong>{step.title}</strong>
						<p>{typo(step.text, lang)}</p>
						{#if step.code}<Command code={step.code} copy={text.copy} copied={text.copied} />{/if}
					</li>
				{/each}
			</ol>
		</div>
	{/if}

	<p class="links">
		<a href={href(docPath(lang, 'install'))}>{text.guide}</a>
		{#if machine.release && level === 2}<a href={href(all)}>{text.every}</a>{/if}
		{#if SOURCE.releases}<a href={SOURCE.releases}>GitHub</a>{/if}
	</p>
</section>

<style>
	section {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		justify-items: center;
		max-width: 60rem;
		margin-inline: auto;
		padding: clamp(5rem, 11vw, 8.5rem) var(--gutter);
		text-align: center;
	}

	.title {
		font-size: clamp(2.5rem, 1.4rem + 3.6vw, 4.5rem);
		line-height: var(--os-font-leading-headline);
		letter-spacing: var(--os-font-tracking-headline);
	}

	.beta {
		max-width: 40rem;
		margin-top: 1rem;
		color: var(--ink-2);
		font-size: 1rem;
		font-weight: 600;
	}

	.chooser {
		display: grid;
		justify-items: center;
		gap: 1.5rem;
		margin-top: 2.75rem;
	}

	.chooser :global(fieldset > div) {
		justify-content: center;
	}

	.finder {
		display: grid;
		width: 100%;
		justify-items: center;
		gap: 0.5rem;
	}

	.finder label {
		font-weight: 600;
	}

	.finder input {
		width: min(100%, 27rem);
		padding: 0.5rem 1rem;
		border: 1px solid var(--ink-2);
		border-radius: 99px;
		background: var(--mist);
		color: var(--ink);
		font: inherit;
		font-size: 1rem;
	}

	.names {
		max-width: 40rem;
		margin-top: 0.5rem;
		color: var(--ink-2);
		font-size: 0.9375rem;
	}

	.answer {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		justify-items: center;
		width: 100%;
		margin-top: 2.75rem;
	}

	.answer > :global(.action + .action) {
		margin-top: 1rem;
	}

	.file {
		margin-top: 0.875rem;
		color: var(--ink-2);
		font-size: 0.9375rem;
		overflow-wrap: anywhere;
	}

	.wait {
		font-size: 1.25rem;
		font-weight: 600;
	}

	details {
		margin-top: 0.5rem;
		font-size: 0.9375rem;
	}

	summary {
		width: fit-content;
		margin-inline: auto;
		padding: 0.25rem 0.5rem;
		color: var(--link);
		cursor: pointer;
		list-style: none;
		text-decoration: underline;
		text-decoration-thickness: 1px;
		text-underline-offset: 0.2em;
	}

	summary::-webkit-details-marker {
		display: none;
	}

	details > code {
		display: block;
		margin-top: 0.5rem;
	}

	.way {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 0.75rem;
		width: min(100%, 48rem);
		margin-top: clamp(2.5rem, 5vw, 3.5rem);
	}

	.way h3 {
		font-size: 1.25rem;
	}

	.way p {
		max-width: 40rem;
		margin-inline: auto;
		margin-bottom: 0.5rem;
		color: var(--ink-2);
	}

	.next {
		width: 100%;
		margin-top: clamp(4rem, 8vw, 6rem);
		scroll-margin-top: 8rem;
		text-align: start;
	}

	h3 {
		font-size: 1.625rem;
		text-align: center;
	}

	ol {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr));
		gap: 2rem 3.5rem;
		margin-top: 2rem;
		padding: 0;
		list-style: none;
		counter-reset: step;
	}

	li {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		align-content: start;
		gap: 0.5rem;
		min-width: 0;
		counter-increment: step;
	}

	li strong {
		font-size: 1.1875rem;
	}

	li strong::before {
		content: counter(step) '. ';
	}

	li p {
		color: var(--ink-2);
	}

	.links {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: 0.5rem 1.75rem;
		margin-top: 3rem;
	}
</style>
