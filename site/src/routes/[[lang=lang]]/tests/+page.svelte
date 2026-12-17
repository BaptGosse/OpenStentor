<script lang="ts">
	import Lamp from '#lib/components/Lamp.svelte';
	import Meta from '#lib/components/Meta.svelte';
	import { KINDS, type CheckState } from '#lib/campaign/types.ts';
	import { SOURCE } from '#lib/config.ts';
	import { formatDate } from '#lib/format.ts';
	import { fill, forms } from '#lib/lang/plural.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const text = $derived(data.tests);
	const STATES = ['passed', 'failed', 'not-run'] as const;
	const total = $derived(data.total.passed + data.total.failed + data.total.notRun);
	const ran = $derived(data.total.passed + data.total.failed);
	const overall = $derived(
		ran === 0
			? fill(forms(data.lang, total, text.none), {})
			: fill(forms(data.lang, total, text.overall), { passed: data.total.passed, failed: data.total.failed, notRun: data.total.notRun })
	);
	const commit = $derived(data.latest?.commit.slice(0, 7) ?? '');
	const sentence = $derived(data.latest ? fill(text.last, { date: formatDate(data.latest.date, data.lang) }).split('{commit}') : []);
	const figures = [
		{ state: 'passed', value: (n: typeof data.total) => n.passed },
		{ state: 'failed', value: (n: typeof data.total) => n.failed },
		{ state: 'not-run', value: (n: typeof data.total) => n.notRun }
	] as const;

	function describe(count: Record<CheckState, number>): string {
		return STATES.filter((s) => count[s] > 0).map((s) => fill(text.count[s], { count: count[s] })).join(', ');
	}
</script>

<Meta noindex title={text.title} description={text.description} />

<div class="page">
	<h1>{text.heading}</h1>
	<p class="lead overall">{overall}</p>
	{#if data.latest}
		<p class="last">
			{sentence[0]}{#if SOURCE.commit(data.latest.commit)}<a href={SOURCE.commit(data.latest.commit)}><code>{commit}</code></a>{:else}<code>{commit}</code>{/if}{sentence[1] ?? ''}
			{#if data.latest.runUrl && SOURCE.open}<a href={data.latest.runUrl}>{text.log}</a>{/if}
		</p>
	{/if}

	<ul class="figures">
		{#each figures as figure (figure.state)}
			<li>
				<Lamp state={figure.state} />
				<b>{figure.value(data.total)}</b>
				<span>{text.states[figure.state]}</span>
			</li>
		{/each}
	</ul>

	<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
	<div class="scroll bay" role="region" aria-label={text.table} tabindex="0">
		<table>
			<thead>
				<tr>
					<th scope="col">{text.area}</th>
					{#each KINDS as kind (kind)}<th scope="col">{text.kinds[kind]}</th>{/each}
					<th scope="col">{text.states.passed}</th>
				</tr>
			</thead>
			<tbody>
				{#each data.areas as area (area.id)}
					<tr>
						<th scope="row" id={`area-${area.id}`}>
							<b>{area.id}</b>
							{text.areas[area.id]}
							<small>
								{#if SOURCE.file(area.file)}<a href={SOURCE.file(area.file)}>{text.book}</a> ({data.chrome.english}){:else}{area.file}{/if}
							</small>
						</th>
						{#each KINDS as kind (kind)}
							{@const cell = area.kinds[kind]}
							<td>
								{#if cell.total}
									<span class="visually-hidden">{describe(cell)}</span>
									<span class="amount" aria-hidden="true">{cell.total}</span>
									<span class="bar" aria-hidden="true">
										<span class="passed" style:flex-grow={cell.passed}></span>
										<span class="failed" style:flex-grow={cell.failed}></span>
										<span style:flex-grow={cell['not-run']}></span>
									</span>
								{:else}
									<span class="visually-hidden">{text.noCheck}</span>
								{/if}
							</td>
						{/each}
						<td class="done">{fill(text.ofTotal, { passed: area.all.passed, total: area.all.total })}</td>
					</tr>
				{/each}
			</tbody>
			<tfoot>
				<tr>
					<th scope="row">{text.byKind}</th>
					{#each KINDS as kind (kind)}
						<td>
							<span class="visually-hidden">{describe(data.kinds[kind])}</span>
							<span class="amount" aria-hidden="true">{data.kinds[kind].total}</span>
							<span class="bar" aria-hidden="true">
								<span class="passed" style:flex-grow={data.kinds[kind].passed}></span>
								<span class="failed" style:flex-grow={data.kinds[kind].failed}></span>
								<span style:flex-grow={data.kinds[kind]['not-run']}></span>
							</span>
						</td>
					{/each}
					<td class="done">{fill(text.ofTotal, { passed: data.total.passed, total })}</td>
				</tr>
			</tfoot>
		</table>
	</div>
	<ul class="key" aria-label={text.key}>
		{#each STATES as state (state)}<li><Lamp {state} /> {text.states[state]}</li>{/each}
	</ul>

	<div class="records">
		<section aria-labelledby="hardware">
			<h2 id="hardware">{text.hardware.title}</h2>
			<p>{text.hardware.text}</p>
			{#if data.sessions.length}
				<div class="scroll">
					<table>
						<thead>
							<tr>
								<th scope="col">{text.hardware.date}</th>
								<th scope="col">{text.hardware.console}</th>
								<th scope="col">{text.hardware.firmware}</th>
								<th scope="col">{text.hardware.passed}</th>
								<th scope="col">{text.hardware.failed}</th>
								<th scope="col">{text.hardware.skipped}</th>
							</tr>
						</thead>
						<tbody>
							{#each data.sessions as session (session.date + session.console + session.firmware)}
								<tr>
									<td>{formatDate(session.date, data.lang)}</td>
									<td>{session.console}</td>
									<td>{session.firmware}</td>
									<td>{session.counts.passed}</td>
									<td>{session.counts.failed}</td>
									<td>{session.counts.skipped}</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{:else}
				<p>{text.hardware.empty}</p>
			{/if}
		</section>

		<section aria-labelledby="campaigns">
			<h2 id="campaigns">{text.campaigns.title}</h2>
			{#if data.campaigns.length}
				<div class="scroll">
					<table>
						<thead>
							<tr>
								<th scope="col">{text.campaigns.date}</th>
								<th scope="col">{text.campaigns.commit}</th>
								<th scope="col">{text.campaigns.passed}</th>
								<th scope="col">{text.campaigns.failed}</th>
								<th scope="col">{text.campaigns.notRun}</th>
								<th scope="col">{text.campaigns.share}</th>
							</tr>
						</thead>
						<tbody>
							{#each data.campaigns as campaign (campaign.id)}
								<tr>
									<td>{#if campaign.runUrl && SOURCE.open}<a href={campaign.runUrl}>{formatDate(campaign.date, data.lang)}</a>{:else}{formatDate(campaign.date, data.lang)}{/if}</td>
									<td>{#if SOURCE.commit(campaign.commit)}<a href={SOURCE.commit(campaign.commit)}><code>{campaign.commit.slice(0, 7)}</code></a>{:else}<code>{campaign.commit.slice(0, 7)}</code>{/if}</td>
									<td>{campaign.passed}</td>
									<td>{campaign.failed}</td>
									<td>{campaign.notRun}</td>
									<td class="share">
										<span class="bar" aria-hidden="true">
											<span class="passed" style:flex-grow={campaign.passed}></span>
											<span class="failed" style:flex-grow={campaign.failed}></span>
											<span style:flex-grow={campaign.notRun}></span>
										</span>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{:else}
				<p>{text.campaigns.empty}</p>
			{/if}
		</section>

		<section aria-labelledby="coverage">
			<h2 id="coverage">{text.coverage.title}</h2>
			{#if data.latest?.coverage.length}
				<table>
					<thead><tr><th scope="col">{text.coverage.crate}</th><th scope="col">{text.coverage.lines}</th></tr></thead>
					<tbody>
						{#each data.latest.coverage as line (line.name)}
							<tr>
								<td><code>{line.name}</code></td>
								<td>{fill(text.coverage.of, { percent: (line.total ? (100 * line.covered) / line.total : 0).toLocaleString(data.lang, { minimumFractionDigits: 1, maximumFractionDigits: 1 }), total: line.total })}</td>
							</tr>
						{/each}
					</tbody>
				</table>
			{:else}
				<p>{text.coverage.empty}</p>
			{/if}
		</section>
	</div>
</div>

<style>
	.overall {
		max-width: 80ch;
	}

	.last {
		margin-top: 0.5rem;
		color: var(--ink-2);
	}

	.figures {
		display: flex;
		flex-wrap: wrap;
		gap: 0.75rem 2.5rem;
		margin: 2rem 0 0;
		padding: 0;
		list-style: none;
	}

	.figures li {
		display: flex;
		align-items: baseline;
		gap: 0.625rem;
	}

	.figures b {
		font-size: 2rem;
		line-height: 1;
		font-variant-numeric: tabular-nums;
	}

	.figures span {
		color: var(--ink-2);
	}

	.bay {
		margin-top: 2rem;
		border-radius: 18px;
		background: var(--mist);
	}

	.bay table {
		width: 100%;
		min-width: 44rem;
	}

	.bay th,
	.bay td {
		padding: 0.75rem 1rem;
		border: 0;
		vertical-align: middle;
	}

	.bay thead th {
		font-size: 0.875rem;
		font-weight: 600;
		white-space: nowrap;
	}

	.bay tbody th {
		min-width: 15rem;
		font-weight: 500;
		line-height: 1.35;
	}

	.bay tr > :first-child {
		position: sticky;
		inset-inline-start: 0;
		z-index: 1;
		background: var(--mist);
	}

	.bay b {
		margin-inline-end: 0.375rem;
		font-variant-numeric: tabular-nums;
	}

	.bay small {
		display: block;
		font-size: 0.875rem;
		font-weight: 400;
		color: var(--ink-2);
	}

	.bay td {
		width: 6.5rem;
	}

	.amount {
		display: block;
		margin-bottom: 0.25rem;
		font-size: 0.9375rem;
		font-variant-numeric: tabular-nums;
	}

	.done {
		font-size: 0.9375rem;
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.bay tfoot :is(th, td) {
		border-top: 1px solid var(--line);
		border-bottom: 0;
	}

	.bar {
		display: flex;
		gap: 1px;
		height: 10px;
		border-radius: 99px;
		overflow: hidden;
		background: var(--raised);
	}

	.bar .passed {
		background: var(--passed);
	}

	.bar .failed {
		background: repeating-linear-gradient(135deg, var(--failed) 0 3px, var(--ground) 3px 5px);
	}

	.key {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem 1.5rem;
		margin-top: 0.75rem;
		padding: 0;
		list-style: none;
		font-size: 0.9375rem;
		color: var(--ink-2);
	}

	.key li {
		display: flex;
		align-items: center;
		gap: 0.4rem;
	}

	.records {
		display: grid;
		gap: 3rem;
		margin-top: 3rem;
		overflow-wrap: anywhere;
	}

	h2 {
		font-size: 1.625rem;
	}

	.records p {
		margin-top: 0.75rem;
		color: var(--ink-2);
	}

	.records .scroll,
	.records table {
		margin-top: 1rem;
	}

	.records td {
		font-variant-numeric: tabular-nums;
	}

	.share {
		width: 30%;
		vertical-align: middle;
	}
</style>
