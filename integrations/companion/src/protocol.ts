export const DEFAULT_HOST = '127.0.0.1'
export const DEFAULT_PORT = 9171

export type ConnectionState =
	| 'searching'
	| 'connecting'
	| 'resyncing'
	| 'connected'
	| 'demo'
	| 'no_access'
	| 'busy'
	| 'protection_needed'
	| 'unsupported'
	| 'failed'
	| string

export interface ChannelInfo {
	channel: number
	label: string
	name: string
	title?: string
	virtual: boolean
	muted: boolean
	listening: boolean
	level: number
}

export interface PadSlotInfo {
	pad: number
	name: string
	assigned: boolean
	active: boolean
	colour?: number | null
	hold?: boolean
}

export interface RecorderInfo {
	state: string
	elapsed_ms: number
	destination?: string | null
	remaining_s?: number | null
}

export interface StateInfo {
	api_version: number
	connection: { state: ConnectionState; detail: string }
	console: { device: string; firmware?: string | null; show: string }
	channels: ChannelInfo[]
	pads: { bank: number; slots: PadSlotInfo[] }
	recorder: RecorderInfo
}

export interface PadListEntry {
	bank: number
	pad: number
	kind: string
	name: string
	active: boolean
	file?: string
}

export interface ConsoleEntry {
	number: number
	name: string
	model: string
	state: string
	shown: boolean
}

export interface RecordingEntry {
	uid: number | null
	name: string
	duration_s?: number | null
}

export interface MeterInfo {
	peak_db: number | null
	rms_db: number | null
	clip: boolean
}

export type ObsLinkState = 'off' | 'connecting' | 'connected' | 'down' | string

export interface ObsInfo {
	state: ObsLinkState
	connected: boolean
	detail?: string
	scenes: string[]
	program: string | null
	preview: string | null
	studio: boolean
	recording: boolean
	streaming: boolean
}

export interface DestinationInfo {
	index: number
	name: string
	kind: string
	code: string
	state: string
	live: boolean
	trouble: boolean
	server?: string
}

export interface StreamingInfo {
	code: string
	state: string
	running: boolean
	on_air: boolean
	destinations: DestinationInfo[]
}

export interface LanOutputInfo {
	name: string
	label: string
	on: boolean
	running: boolean
	text: string
	address?: string
	who: string
	private: boolean
	listeners?: number
	packets?: number
}

export interface LanInfo {
	sharing: boolean
	outputs: LanOutputInfo[]
}

export interface MixStripInfo {
	channel: number
	source: string
	name: string
	in: boolean
	muted: boolean
	level_db: number
	pan: number
}

export interface MixInfo {
	id: number
	name: string
	stereo: boolean
	limiter: boolean
	offer: boolean
	channels: MixStripInfo[]
}

export interface CompositionEntry {
	id: number
	name: string
	colour: number
	steps: number
	running: boolean
}

export interface CompositionsInfo {
	compositions: CompositionEntry[]
}

export interface MixesInfo {
	mixes: MixInfo[]
}

export type ApiEvent =
	| { topic: 'connection'; state: ConnectionState; detail: string; console?: string }
	| ({ topic: 'channel'; console?: string } & ChannelInfo)
	| { topic: 'pad'; bank: number; pad: number; name: string; active: boolean; console?: string }
	| { topic: 'bank'; bank: number; console?: string }
	| ({ topic: 'recorder'; console?: string } & RecorderInfo)
	| { topic: 'meters'; channels: MeterInfo[]; main: MeterInfo; console?: string }
	| ({ topic: 'obs'; console?: string } & ObsInfo)
	| ({ topic: 'streaming'; console?: string } & StreamingInfo)
	| ({ topic: 'lan'; console?: string } & LanInfo)
	| ({ topic: 'mixes'; console?: string } & MixesInfo)

export type Topic =
	'connection' | 'channel' | 'pad' | 'bank' | 'recorder' | 'meters' | 'obs' | 'streaming' | 'lan' | 'mixes'

export interface ApiErrorInfo {
	code: number
	message: string
	dataCode?: string
}

export type Incoming =
	| { kind: 'result'; id: number; result: unknown }
	| { kind: 'error'; id: number | null; error: ApiErrorInfo }
	| { kind: 'event'; event: ApiEvent }
	| { kind: 'invalid' }

export type Params = Record<string, unknown>

/** Builds one JSON-RPC 2.0 request frame; `console` is added to `params` when given. */
export function encodeRequest(id: number, method: string, params?: Params, console?: number | string | null): string {
	const all: Params = { ...params }
	if (console !== undefined && console !== null && console !== '') all.console = console
	const body: Record<string, unknown> = { jsonrpc: '2.0', id, method }
	if (Object.keys(all).length > 0) body.params = all
	return JSON.stringify(body)
}

const TOPICS: readonly string[] = [
	'connection',
	'channel',
	'pad',
	'bank',
	'recorder',
	'meters',
	'obs',
	'streaming',
	'lan',
	'mixes',
]

function isRecord(value: unknown): value is Record<string, unknown> {
	return typeof value === 'object' && value !== null && !Array.isArray(value)
}

/** Reads one text frame of the WebSocket: an answer, an error or an `event` notification. */
export function parseIncoming(text: string): Incoming {
	let json: unknown
	try {
		json = JSON.parse(text)
	} catch {
		return { kind: 'invalid' }
	}
	if (!isRecord(json)) return { kind: 'invalid' }
	if (json.method === 'event') {
		const params = json.params
		if (isRecord(params) && typeof params.topic === 'string' && TOPICS.includes(params.topic)) {
			return { kind: 'event', event: params as unknown as ApiEvent }
		}
		return { kind: 'invalid' }
	}
	if (isRecord(json.error)) {
		const data = json.error.data
		return {
			kind: 'error',
			id: typeof json.id === 'number' ? json.id : null,
			error: {
				code: typeof json.error.code === 'number' ? json.error.code : -32603,
				message: typeof json.error.message === 'string' ? json.error.message : 'error',
				dataCode: isRecord(data) && typeof data.code === 'string' ? data.code : undefined,
			},
		}
	}
	if (typeof json.id === 'number' && 'result' in json) {
		return { kind: 'result', id: json.id, result: json.result }
	}
	return { kind: 'invalid' }
}

export function socketUrl(host: string, port: number, token: string): string {
	const bracketed = host.includes(':') && !host.startsWith('[') ? `[${host}]` : host
	return `ws://${bracketed}:${port}/?token=${encodeURIComponent(token)}`
}

/** The colours of the console's twelve pad colours, in the order of `colour` in `state.get`. */
export const PAD_PALETTE: readonly number[] = [
	0xdd1919, 0xff7a00, 0xffb800, 0xffe600, 0x7ecc00, 0x00b800, 0x00daa6, 0x00cbf8, 0x0047ff, 0x7000ff, 0xad00ff,
	0xff00e5,
]

export const PAD_COLOUR_NAMES: readonly string[] = [
	'Red',
	'Orange',
	'Amber',
	'Yellow',
	'Lime',
	'Green',
	'Mint',
	'Cyan',
	'Blue',
	'Violet',
	'Purple',
	'Pink',
]

export const NO_PAD_COLOUR = 0x5a5a64

export function padColour(index: number | null | undefined): number {
	if (index === null || index === undefined) return NO_PAD_COLOUR
	return PAD_PALETTE[index] ?? NO_PAD_COLOUR
}
