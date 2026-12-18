import { EventEmitter } from 'node:events'
import type { SocketLike } from '../src/client.js'
import type { StateInfo } from '../src/protocol.js'

export class FakeSocket extends EventEmitter implements SocketLike {
	sent: string[] = []
	closed = false

	constructor(readonly url: string) {
		super()
	}

	send(data: string): void {
		this.sent.push(data)
	}

	close(): void {
		this.closed = true
	}

	requests(): { id: number; method: string; params?: Record<string, unknown> }[] {
		return this.sent.map((s) => JSON.parse(s) as { id: number; method: string; params?: Record<string, unknown> })
	}

	answer(id: number, result: unknown): void {
		this.emit('message', JSON.stringify({ jsonrpc: '2.0', id, result }))
	}

	fail(id: number, code: number, dataCode: string, message = 'no'): void {
		this.emit('message', JSON.stringify({ jsonrpc: '2.0', id, error: { code, message, data: { code: dataCode } } }))
	}

	event(params: Record<string, unknown>): void {
		this.emit('message', JSON.stringify({ jsonrpc: '2.0', method: 'event', params }))
	}
}

export function sampleState(): StateInfo {
	return {
		api_version: 1,
		connection: { state: 'connected', detail: '' },
		console: { device: 'RØDECaster Pro II', firmware: '1.7.7', show: 'Morning' },
		channels: Array.from({ length: 9 }, (_, i) => ({
			channel: i + 1,
			label: i < 6 ? String(i + 1) : `V${i - 5}`,
			name: i === 0 ? 'Combo 1' : '',
			title: i === 0 ? 'Alice' : undefined,
			virtual: i >= 6,
			muted: i === 1,
			listening: false,
			level: 0.5,
		})),
		pads: {
			bank: 2,
			slots: [
				{ pad: 1, name: 'Applause', assigned: true, active: false, colour: 3, hold: false },
				{ pad: 2, name: 'Horn', assigned: true, active: true, colour: 0, hold: true },
				{ pad: 3, name: '', assigned: false, active: false, colour: null, hold: false },
			],
		},
		recorder: { state: 'idle', elapsed_ms: 0, destination: 'SD card', remaining_s: 7200 },
	}
}
