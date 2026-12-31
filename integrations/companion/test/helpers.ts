import { EventEmitter } from 'node:events'
import type { SocketLike } from '../src/client.js'
import type { CompositionsInfo, LanInfo, MixesInfo, ObsInfo, StateInfo, StreamingInfo } from '../src/protocol.js'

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

export function sampleObs(): ObsInfo {
	return {
		state: 'connected',
		connected: true,
		scenes: ['Intro', 'Interview', 'Outro'],
		program: 'Intro',
		preview: 'Interview',
		studio: true,
		recording: false,
		streaming: false,
	}
}

export function sampleStreaming(): StreamingInfo {
	return {
		code: 'on',
		state: 'On air',
		running: true,
		on_air: true,
		destinations: [
			{
				index: 1,
				name: 'Main radio',
				kind: 'icecast',
				code: 'live',
				state: 'Live for 1:05',
				live: true,
				trouble: false,
			},
			{
				index: 2,
				name: 'Backup',
				kind: 'icecast',
				code: 'retrying',
				state: 'Trying again',
				live: false,
				trouble: true,
			},
		],
	}
}

export function sampleLan(): LanInfo {
	const output = (name: string, label: string, on: boolean, address = '') => ({
		name,
		label,
		on,
		running: on,
		text: '',
		address: address || undefined,
		who: '',
		private: false,
	})
	return {
		sharing: true,
		outputs: [
			output('http', 'HTTP stream', true, 'http://192.168.1.20:9174/listen'),
			output('rtp', 'RTP stream', false),
			output('rtsp', 'RTSP stream', false),
			output('ndi', 'NDI audio', false),
			output('vban-send', 'VBAN intercom, send', false),
			output('vban-receive', 'VBAN intercom, receive', false),
		],
	}
}

export function sampleMixes(): MixesInfo {
	return {
		mixes: [
			{
				id: 3,
				name: 'Radio',
				stereo: true,
				limiter: true,
				offer: false,
				channels: [
					{ channel: 1, source: 'main', name: 'Main mix', in: false, muted: false, level_db: 0, pan: 0 },
					{ channel: 2, source: 'fader-1', name: 'Alice', in: true, muted: true, level_db: -6, pan: 0 },
					{ channel: 3, source: 'fader-2', name: 'Bob', in: true, muted: false, level_db: 0, pan: 0 },
				],
			},
		],
	}
}

export function sampleCompositions(): CompositionsInfo {
	return {
		compositions: [
			{ id: 1, name: 'Interview', colour: 3, steps: 5, running: false },
			{ id: 2, name: 'Be right back', colour: 7, steps: 3, running: false },
		],
	}
}
