<script lang="ts">
	import { NAME } from '#lib/brand.ts';
		import Choice from '#lib/components/Choice.svelte';
	import Lamp from '#lib/components/Lamp.svelte';
	import Meta from '#lib/components/Meta.svelte';
	import { KINDS, type CheckState, type Kind } from '#lib/campaign/types.ts';
	import { SOURCE } from '#lib/config.ts';
	import { formatDate, formatDuration, plural } from '#lib/format.ts';
	import { generated } from '#lib/generated.ts';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const STATE_TEXT: Record<CheckState, string> = { passed: 'Passed', failed: 'Failed', 'not-run': 'Not run yet' };
	const OUTCOME_TEXT = { passed: 'Passed', failed: 'Failed', skipped: 'Skipped' };
	const KIND_TEXT: Record<Kind, string> = { static: 'Static', unit: 'Unit', e2e: 'End to end', hardware: 'Hardware' };

	let kind = $state<Kind | 'all'>('all');
	let outcome = $state<CheckState | 'all'>('all');
	let query = $state('');

	const checks = $derived(data.epics.flatMap((e) => e.checks));
	const total = $derived(checks.length);
	const kinds = $derived([
		{ value: 'all' as const, label: 'All kinds' },
		...KINDS.map((k) => ({ value: k, label: KIND_TEXT[k], count: checks.filter((c) => c.kind === k).length }))
	]);
	const states = $derived([
		{ value: 'all' as const, label: 'All results' },
		{ value: 'failed' as const, label: 'Failed', count: data.total.failed },
		{ value: 'passed' as const, label: 'Passed', count: data.total.passed },
		{ value: 'not-run' as const, label: 'Not run yet', count: data.total.notRun }
	]);
	const words = $derived(query.toLowerCase().split(/\s+/).filter(Boolean));
	const log = $derived(
		data.epics
			.map((epic) => ({
				...epic,
				checks: epic.checks.filter(
					(c) =>
						(kind === 'all' || c.kind === kind) &&
						(outcome === 'all' || c.state === outcome) &&
						words.every((w) => `${c.id} ${c.check} ${c.expected}`.toLowerCase().includes(w))
				)
			}))
			.filter((epic) => epic.checks.length)
	);
	const shown = $derived(log.reduce((n, e) => n + e.checks.length, 0));
	const ran = $derived(data.total.passed + data.total.failed);

	const count = (list: { state: CheckState }[], state: CheckState) => list.filter((c) => c.state === state).length;

	function describe(list: { state: CheckState }[]): string {
		const parts = (['passed', 'failed', 'not-run'] as const)
			.map((s) => ({ n: count(list, s), text: STATE_TEXT[s].toLowerCase() }))
			.filter((p) => p.n > 0);
		return parts.map((p) => `${p.n} ${p.text}`).join(', ');
	}
</script>

<Meta noindex title={`${NAME} tests and results`} description={`Every check planned for ${NAME}, with the result of the last test campaign on a simulated console and on real hardware.`} />

<div class="page">
	<h1>Tests</h1>
	<p class="lead overall">
		{#if ran === 0}
			{plural(total, 'check is', 'checks are')} written and none has been run yet.
		{:else}
			{data.total.passed} of {total} checks passed, {data.total.failed} failed and {data.total.notRun} have not been run.
		{/if}
		{#if data.latest}
			Last campaign on {formatDate(data.latest.date)}, commit
			{#if SOURCE.commit(data.latest.commit)}<a href={SOURCE.commit(data.latest.commit)}><code>{data.latest.commit.slice(0, 7)}</code></a>{:else}<code>{data.latest.commit.slice(0, 7)}</code>{/if}{#if data.latest.runUrl && SOURCE.open}, <a href={data.latest.runUrl}>full log</a>{/if}.
		{/if}
	</p>

	<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
	<div class="scroll bay" role="region" aria-label="Checks by epic and kind" tabindex="0">
		<table>
			<thead>
				<tr>
					<td></td>
					{#each data.epics as epic (epic.number)}
						<th scope="col"><a href={`#epic-${epic.number}`}><b>{epic.number}</b> {epic.title}</a></th>
					{/each}
				</tr>
			</thead>
			<tbody>
				{#each KINDS as row (row)}
					<tr>
						<th scope="row">{KIND_TEXT[row]}</th>
						{#each data.epics as epic (epic.number)}
							{@const cell = epic.checks.filter((c) => c.kind === row)}
							<td>
								{#if cell.length}
									<span class="visually-hidden">{describe(cell)}</span>
									<span class="lamps" aria-hidden="true">
										{#each cell as check (check.id)}<Lamp state={check.state} />{/each}
									</span>
								{:else}
									<span class="visually-hidden">No check</span>
								{/if}
							</td>
						{/each}
					</tr>
				{/each}
			</tbody>
			<tfoot>
				<tr>
					<th scope="row">Passed</th>
					{#each data.epics as epic (epic.number)}
						<td>{count(epic.checks, 'passed')} of {epic.checks.length}</td>
					{/each}
				</tr>
			</tfoot>
		</table>
	</div>
	<ul class="key" aria-label="Key">
		<li><Lamp state="passed" /> passed</li>
		<li><Lamp state="failed" /> failed</li>
		<li><Lamp state="not-run" /> not run yet</li>
	</ul>

	<div class="filters">
		<Choice legend="Kind" options={kinds} bind:value={kind} />
		<Choice legend="Result" options={states} bind:value={outcome} />
		<label class="find">
			<span class="visually-hidden">Search the checks</span>
			<input class="search" type="search" placeholder="Search the checks" bind:value={query} />
		</label>
		<p class="shown" role="status">{shown === total ? '' : `${plural(shown, 'check')} shown`}</p>
	</div>

	{#each log as epic (epic.number)}
		<section aria-labelledby={`epic-${epic.number}`}>
			<header>
				<h2 id={`epic-${epic.number}`}>{epic.number} {epic.title}</h2>
				{#if SOURCE.open}<p><a href={SOURCE.issue(epic.number)}>Issue {Number(epic.number)}</a> <a href={SOURCE.file(epic.file)}>Test book</a></p>{:else}<p>Issue {Number(epic.number)}, {epic.file}</p>{/if}
			</header>
			{#each epic.checks as check (check.id)}
				<details>
					<summary>
						<Lamp state={check.state} />
						<span class="id">{check.id}</span>
						<span class="kind">{KIND_TEXT[check.kind]}</span>
						<!-- eslint-disable-next-line svelte/no-at-html-tags -- rendered from the test book at build time -->
						<span class="what">{@html check.check}</span>
						<span class={['result', check.state]}>{STATE_TEXT[check.state]}</span>
					</summary>
					<div class="more">
						<dl>
							<dt>Expected</dt>
							<!-- eslint-disable-next-line svelte/no-at-html-tags -- rendered from the test book at build time -->
							<dd>{@html check.expected}</dd>
							{#if check.ms !== null}
								<dt>Duration</dt>
								<dd>{formatDuration(check.ms)}</dd>
							{/if}
							{#if check.note}
								<dt>Note</dt>
								<dd>{check.note}</dd>
							{/if}
							<dt>Source</dt>
							<dd>{#if SOURCE.open}<a href={`${SOURCE.file(epic.file)}?plain=1#L${check.line}`}>{epic.file}, line {check.line}</a>{:else}{epic.file}, line {check.line}{/if}</dd>
						</dl>
						{#if check.runs.length}
							<ul class="runs">
								{#each check.runs as run, index (index)}
									<li>
										<Lamp state={run.outcome === 'skipped' ? 'not-run' : run.outcome} />
										<div>
											{#if run.session}
												{OUTCOME_TEXT[run.outcome]} on {formatDate(run.session.date)} by {run.session.tester}, {run.session.console}, firmware {run.session.firmware}.
												{#if SOURCE.open}<a href={SOURCE.file(run.session.file)}>Session</a>{/if}
											{:else}
												<span class="visually-hidden">{OUTCOME_TEXT[run.outcome]}:</span>
												<code>{run.name}</code>
												<small>{run.suite}{run.platform ? ` on ${run.platform}` : ''}{run.ms === null ? '' : `, ${formatDuration(run.ms)}`}</small>
											{/if}
											{#if run.message}<pre><code>{run.message}</code></pre>{/if}
											{#if data.latest}
												{#each run.evidence as image (image)}
													<img src={generated(`evidence/${data.latest.id}/${image}`)} alt={`Screenshot taken by “${run.name}”`} loading="lazy" />
												{/each}
											{/if}
										</div>
									</li>
								{/each}
							</ul>
							{#if check.hidden}<p>{plural(check.hidden, 'more test')} in the full log.</p>{/if}
						{/if}
					</div>
				</details>
			{/each}
		</section>
	{:else}
		<p class="nothing">No check matches these filters.</p>
	{/each}

	<div class="records">
		<section aria-labelledby="campaigns">
			<h2 id="campaigns">Campaigns</h2>
			{#if data.campaigns.length}
				<table>
					<thead>
						<tr><th scope="col">Date</th><th scope="col">Commit</th><th scope="col">Passed</th><th scope="col">Failed</th><th scope="col">Not run</th><th scope="col">Share</th></tr>
					</thead>
					<tbody>
						{#each data.campaigns as campaign (campaign.id)}
							<tr>
								<td>{#if campaign.runUrl && SOURCE.open}<a href={campaign.runUrl}>{formatDate(campaign.date)}</a>{:else}{formatDate(campaign.date)}{/if}</td>
								<td>{#if SOURCE.open}<a href={SOURCE.commit(campaign.commit)}><code>{campaign.commit.slice(0, 7)}</code></a>{:else}<code>{campaign.commit.slice(0, 7)}</code>{/if}</td>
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
			{:else}
				<p>The first campaign will be listed here with its counts and a link to its log.</p>
			{/if}
		</section>

		<section aria-labelledby="coverage">
			<h2 id="coverage">Coverage</h2>
			{#if data.latest?.coverage.length}
				<table>
					<thead><tr><th scope="col">Crate</th><th scope="col">Lines run by the tests</th></tr></thead>
					<tbody>
						{#each data.latest.coverage as line (line.name)}
							<tr>
								<td><code>{line.name}</code></td>
								<td>{line.total ? ((100 * line.covered) / line.total).toFixed(1) : '0.0'}% of {line.total}</td>
							</tr>
						{/each}
					</tbody>
				</table>
			{:else}
				<p>Measured with the unit tests, so there is no figure yet.</p>
			{/if}
		</section>
	</div>
</div>

<style>
	.overall {
		max-width: 80ch;
	}

	/* Patch bay */

	.bay {
		width: fit-content;
		max-width: 100%;
		margin-top: 2rem;
		border-radius: 18px;
		background: var(--mist);
	}

	.bay table {
		width: auto;
	}

	.bay th,
	.bay td {
		padding: 0.875rem 1rem;
		border: 0;
	}

	.bay tr > :first-child {
		position: sticky;
		inset-inline-start: 0;
		z-index: 1;
		background: var(--mist);
		white-space: nowrap;
	}

	.bay thead th {
		width: 8.5rem;
		min-width: 8.5rem;
		font-size: 0.875rem;
		font-weight: 400;
		line-height: 1.3;
	}

	.bay thead a {
		color: inherit;
		text-decoration: none;
	}

	.bay thead a:hover {
		text-decoration: underline;
	}

	.bay b {
		display: block;
		font-size: 1.5rem;
		font-weight: 600;
		line-height: 1.2;
		font-variant-numeric: tabular-nums;
	}

	.bay tfoot :is(th, td) {
		border-bottom: 0;
		font-size: 0.875rem;
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.lamps {
		display: grid;
		grid-template-columns: repeat(5, 12px);
		gap: 5px;
	}

	.key {
		display: flex;
		gap: 1.5rem;
		margin-top: 0.75rem;
		padding: 0;
		list-style: none;
		font-size: 0.875rem;
		color: var(--ink-2);
	}

	.key li {
		display: flex;
		align-items: center;
		gap: 0.4rem;
	}

	/* Log */

	.filters {
		margin-top: 3rem;
	}

	.find {
		flex: 0 1 16rem;
	}

	.shown {
		font-size: 0.9375rem;
		color: var(--ink-2);
	}

	section {
		margin-top: 4rem;
	}

	section header {
		display: flex;
		flex-wrap: wrap;
		justify-content: space-between;
		align-items: baseline;
		gap: 0.25rem 1.5rem;
		padding-bottom: 0.75rem;
	}

	section header p {
		display: flex;
		gap: 1.25rem;
		font-size: 0.9375rem;
	}

	h2 {
		font-size: 1.625rem;
		font-variant-numeric: tabular-nums;
	}

	details {
		border-top: 1px solid var(--line);
		font-size: 0.9375rem;
		line-height: 1.45;
	}

	summary {
		display: grid;
		grid-template-columns: 12px 4.25rem 5.5rem minmax(0, 1fr) 6rem 0.5rem;
		gap: 0.75rem;
		align-items: baseline;
		padding-block: 0.625rem;
		list-style: none;
		cursor: pointer;
	}

	summary::-webkit-details-marker {
		display: none;
	}

	summary:hover,
	details[open] > summary {
		background: var(--mist);
	}

	summary :global(svg) {
		align-self: start;
		margin-top: 0.3rem;
	}

	summary::after {
		content: '';
		width: 0.4375rem;
		height: 0.4375rem;
		border: solid var(--ink-2);
		border-width: 0 1.5px 1.5px 0;
		rotate: 45deg;
		translate: 0 -0.125rem;
	}

	details[open] > summary::after {
		rotate: 225deg;
		translate: 0 0.125rem;
	}

	.id {
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}

	.kind,
	.result {
		color: var(--ink-2);
	}

	.result {
		text-align: end;
	}

	.result.passed {
		color: var(--passed);
	}

	.result.failed {
		color: var(--failed);
		font-weight: 600;
	}

	.more {
		padding: 0.5rem 0 1.25rem calc(12px + 0.75rem);
	}

	dl {
		display: grid;
		grid-template-columns: 4.25rem minmax(0, 1fr);
		gap: 0.25rem 0.75rem;
	}

	dt {
		color: var(--ink-2);
	}

	dd {
		margin: 0;
		max-width: 80ch;
	}

	.runs {
		margin-top: 0.875rem;
		padding: 0;
		list-style: none;
	}

	.runs li {
		display: grid;
		grid-template-columns: 12px minmax(0, 1fr);
		gap: 0.75rem;
		padding-block: 0.25rem;
	}

	.runs :global(svg) {
		margin-top: 0.3rem;
	}

	.runs small {
		margin-inline-start: 0.5rem;
		color: var(--ink-2);
	}

	.runs pre,
	.runs img {
		margin-top: 0.5rem;
	}

	.runs img {
		max-width: min(100%, 40rem);
		border-radius: 10px;
	}

	.nothing {
		margin-top: 2.5rem;
	}

	/* Campaigns and coverage */

	.records {
		display: grid;
		grid-template-columns: minmax(0, 2fr) minmax(0, 1fr);
		gap: 0 4rem;
		margin-top: 2rem;
	}

	.records h2 {
		padding-bottom: 0.75rem;
	}

	.records p {
		margin-top: 0.75rem;
		color: var(--ink-2);
	}

	.records {
		overflow-wrap: anywhere;
	}

	.records td {
		font-variant-numeric: tabular-nums;
	}

	.share {
		width: 30%;
		padding-inline-end: 0;
		vertical-align: middle;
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

	@media (max-width: 60rem) {
		.records {
			grid-template-columns: minmax(0, 1fr);
		}
	}

	@media (max-width: 46rem) {
		summary {
			grid-template-columns: 12px auto 1fr auto 0.5rem;
			gap: 0.125rem 0.625rem;
		}

		.what {
			grid-area: 2 / 2 / auto / -1;
		}

		.more {
			padding-inline-start: 0;
		}

		.share,
		.records th:last-child {
			display: none;
		}

		.bay thead th {
			min-width: 6.75rem;
		}
	}
</style>
