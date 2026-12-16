/**
 * Why the film stops, or does not start. `slow` and `lost` may pass, `missing` is a file that could not be loaded,
 * `room` waits for another window, `refused` is final.
 */
export type Fault = 'slow' | 'lost' | 'missing' | 'room' | 'refused';

export class Refusal extends Error {
	readonly fault: Fault;

	constructor(fault: Fault, options?: ErrorOptions) {
		super(fault, options);
		this.fault = fault;
	}
}
