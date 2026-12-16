export const KINDS = ['static', 'unit', 'e2e', 'hardware'] as const;
export type Kind = (typeof KINDS)[number];

/** One line of the test book. */
export interface Check {
	id: string;
	epic: string;
	kind: Kind;
	check: string;
	expected: string;
	file: string;
	line: number;
}

export interface Epic {
	number: string;
	title: string;
	file: string;
	checks: Check[];
}

export type Outcome = 'passed' | 'failed' | 'skipped';

/** One thing that was run, whatever tool ran it. */
export interface Run {
	kind: Kind;
	/** nextest binary id, tool name or scenario name. */
	suite: string;
	name: string;
	outcome: Outcome;
	ms: number | null;
	message?: string;
	platform?: string;
	/** Test book lines this run proves by itself. */
	proves?: string[];
	/** Command that was run, compared with the commands of the test book. */
	command?: string;
	/** Screenshots, relative to the evidence folder of the campaign. */
	evidence?: string[];
	/** Hardware sessions only. */
	session?: HardwareSession;
}

export interface HardwareSession {
	date: string;
	tester: string;
	console: string;
	firmware: string;
	file: string;
}

export interface CoverageLine {
	name: string;
	covered: number;
	total: number;
}

export interface Tally {
	passed: number;
	failed: number;
	notRun: number;
}

/** File written by the Tests workflow, one per campaign. */
export interface Campaign {
	format: 'openstentor-campaign';
	version: 1;
	id: string;
	date: string;
	commit: string;
	runUrl: string | null;
	runs: Run[];
	coverage: CoverageLine[];
	/** Counts against the test book of that commit, frozen for the history. */
	tally: Tally;
}

export type CheckState = 'passed' | 'failed' | 'not-run';

export interface CheckResult {
	state: CheckState;
	runs: Run[];
	/** Why a line that looks covered is still not run. */
	note?: string;
}
