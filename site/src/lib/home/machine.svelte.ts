import { dev } from '$app/env';
import { detect, fileFor, type Choice } from '#lib/downloads.ts';
import type { ReleaseState } from '#lib/server/releases.ts';

/** The machine of the visitor and the file made for it, shared by the buttons and the chooser. */
export class Machine {
	#given = $state.raw<ReleaseState>({ status: 'none' });
	choice = $state<Choice>({ system: 'linux', family: 'fedora', processor: 'x86-64', bsd: 'freebsd14' });
	/** Whether the browser said enough to name a file. */
	sure = $state(false);

	constructor(state: ReleaseState) {
		this.#given = state;
	}

	readonly state = $derived(this.#given);
	readonly release = $derived(this.#given.status === 'released' ? this.#given.release : null);
	readonly file = $derived(this.release ? fileFor(this.release.assets, this.choice) : null);

	async look() {
		if (dev && new URLSearchParams(location.search).has('sample')) this.#given = (await import('./sample.ts')).SAMPLE;
		const { system, family, processor, bsd } = await detect();
		this.choice = { system: system ?? 'linux', family: family ?? 'fedora', processor: processor ?? 'x86-64', bsd: bsd ?? 'freebsd14' };
		this.sure = system === 'macos' || Boolean(system && processor && (system === 'windows' || family || bsd));
	}
}
