import type {
	ApiEvent,
	ChannelInfo,
	ConsoleEntry,
	LanInfo,
	LanOutputInfo,
	MeterInfo,
	CompositionEntry,
	MixInfo,
	ObsInfo,
	PadListEntry,
	PadSlotInfo,
	RecorderInfo,
	RecordingEntry,
	StateInfo,
	StreamingInfo,
} from './protocol.js'

export const CHANNEL_COUNT = 9
export const PAD_COUNT = 8
export const BANK_COUNT = 8
export const MIX_VARIABLES = 4
export const METER_FLOOR_DB = -120
/** The outputs that share the sound on the network, as `lan.output` names them. */
export const LAN_OUTPUTS: readonly { id: string; label: string }[] = [
	{ id: 'http', label: 'HTTP stream' },
	{ id: 'rtp', label: 'RTP stream' },
	{ id: 'rtsp', label: 'RTSP stream' },
	{ id: 'ndi', label: 'NDI audio' },
	{ id: 'vban-send', label: 'VBAN intercom, send' },
	{ id: 'vban-receive', label: 'VBAN intercom, receive' },
]

export function noObs(): ObsInfo {
	return {
		state: 'off',
		connected: false,
		scenes: [],
		program: null,
		preview: null,
		studio: false,
		recording: false,
		streaming: false,
	}
}

export function noStreaming(): StreamingInfo {
	return { code: 'off', state: '', running: false, on_air: false, destinations: [] }
}

export type LinkState = 'connecting' | 'ok' | 'bad_token' | 'unreachable'

export interface PadEntry {
	name: string
	active: boolean
	assigned: boolean
	colour: number | null
	hold: boolean
}

export interface MeterReading {
	peakDb: number
	rmsDb: number
	clip: boolean
}

function meter(info: MeterInfo | undefined): MeterReading {
	const db = (value: number | null | undefined) =>
		typeof value === 'number' && Number.isFinite(value) ? value : METER_FLOOR_DB
	return { peakDb: db(info?.peak_db), rmsDb: db(info?.rms_db), clip: info?.clip === true }
}

export function formatClock(milliseconds: number): string {
	const total = Math.max(0, Math.floor(milliseconds / 1000))
	const hours = Math.floor(total / 3600)
	const minutes = Math.floor((total % 3600) / 60)
	const seconds = total % 60
	const two = (n: number) => String(n).padStart(2, '0')
	return hours > 0 ? `${hours}:${two(minutes)}:${two(seconds)}` : `${two(minutes)}:${two(seconds)}`
}

export function channelDisplayName(channel: ChannelInfo): string {
	return channel.title || channel.name || channel.label
}

export type VariableMap = Record<string, string | number | boolean>

/** What the module knows about the console, rebuilt from `state.get` and kept up to date by events. */
export class ConsoleModel {
	link: LinkState = 'connecting'
	consoleName = ''
	connectionState = ''
	connectionDetail = ''
	device = ''
	firmware = ''
	show = ''
	bank = 1
	channels = new Map<number, ChannelInfo>()
	pads = new Map<string, PadEntry>()
	recorder: RecorderInfo = { state: 'unknown', elapsed_ms: 0 }
	recordings: RecordingEntry[] = []
	meters = new Map<number, MeterReading>()
	mainMeter: MeterReading = meter(undefined)
	obs: ObsInfo = noObs()
	streaming: StreamingInfo = noStreaming()
	lan: LanInfo = { sharing: false, outputs: [] }
	mixes: MixInfo[] = []
	compositions: CompositionEntry[] = []

	get consoleConnected(): boolean {
		return this.link === 'ok' && (this.connectionState === 'connected' || this.connectionState === 'demo')
	}

	setLink(link: LinkState): void {
		this.link = link
		if (link !== 'ok') this.connectionState = ''
	}

	clear(): void {
		this.consoleName = ''
		this.connectionState = ''
		this.connectionDetail = ''
		this.device = ''
		this.firmware = ''
		this.show = ''
		this.bank = 1
		this.channels.clear()
		this.pads.clear()
		this.recorder = { state: 'unknown', elapsed_ms: 0 }
		this.meters.clear()
		this.mainMeter = meter(undefined)
		this.obs = noObs()
		this.streaming = noStreaming()
		this.lan = { sharing: false, outputs: [] }
		this.mixes = []
		this.compositions = []
	}

	private static key(bank: number, pad: number): string {
		return `${bank}:${pad}`
	}

	/** Replaces everything `state.get` describes; the other banks are kept until `applyPadList`. */
	applyState(state: StateInfo): void {
		this.connectionState = state.connection.state
		this.connectionDetail = state.connection.detail
		this.device = state.console.device
		this.firmware = state.console.firmware ?? ''
		this.show = state.console.show
		this.channels.clear()
		for (const channel of state.channels) this.channels.set(channel.channel, channel)
		this.bank = state.pads.bank
		for (let pad = 1; pad <= PAD_COUNT; pad++) this.pads.delete(ConsoleModel.key(state.pads.bank, pad))
		for (const slot of state.pads.slots) this.setSlot(state.pads.bank, slot)
		this.recorder = state.recorder
	}

	private setSlot(bank: number, slot: PadSlotInfo): void {
		this.pads.set(ConsoleModel.key(bank, slot.pad), {
			name: slot.name,
			active: slot.active,
			assigned: slot.assigned,
			colour: slot.colour ?? null,
			hold: slot.hold === true,
		})
	}

	/** Adds the pads of the banks that `state.get` does not describe, without touching the current bank. */
	applyPadList(list: PadListEntry[]): void {
		for (const entry of list) {
			if (entry.bank === this.bank) continue
			this.pads.set(ConsoleModel.key(entry.bank, entry.pad), {
				name: entry.name,
				active: entry.active,
				assigned: true,
				colour: null,
				hold: false,
			})
		}
	}

	applyConsoles(consoles: ConsoleEntry[], wanted: number | null): void {
		const found = wanted ? consoles.find((c) => c.number === wanted) : consoles.find((c) => c.shown)
		if (found) this.consoleName = found.name
	}

	/** Applies one event; returns the groups of things that changed. */
	applyEvent(event: ApiEvent): Set<Change> {
		const changed = new Set<Change>()
		switch (event.topic) {
			case 'connection':
				this.connectionState = event.state
				this.connectionDetail = event.detail
				changed.add('connection')
				break
			case 'channel': {
				const { topic: _topic, console: _console, ...channel } = event
				this.channels.set(channel.channel, channel)
				changed.add('channel')
				break
			}
			case 'pad': {
				const key = ConsoleModel.key(event.bank, event.pad)
				const before = this.pads.get(key)
				this.pads.set(key, {
					name: event.name,
					active: event.active,
					assigned: before?.assigned ?? true,
					colour: before?.colour ?? null,
					hold: before?.hold ?? false,
				})
				changed.add('pad')
				if (before === undefined || before.name !== event.name) changed.add('pad_layout')
				break
			}
			case 'bank':
				this.bank = event.bank
				changed.add('bank')
				changed.add('pad_layout')
				break
			case 'recorder': {
				const { topic: _topic, console: _console, ...recorder } = event
				this.recorder = recorder
				changed.add('recorder')
				break
			}
			case 'meters':
				this.meters.clear()
				event.channels.forEach((m, i) => this.meters.set(i + 1, meter(m)))
				this.mainMeter = meter(event.main)
				changed.add('meters')
				break
			case 'obs': {
				const { topic: _topic, console: _console, ...obs } = event
				this.obs = obs
				changed.add('obs')
				break
			}
			case 'streaming': {
				const { topic: _topic, console: _console, ...streaming } = event
				this.streaming = streaming
				changed.add('streaming')
				break
			}
			case 'lan': {
				const { topic: _topic, console: _console, ...lan } = event
				this.lan = lan
				changed.add('lan')
				break
			}
			case 'mixes':
				this.mixes = event.mixes
				changed.add('mixes')
				break
		}
		return changed
	}

	/** The mix of this number (`mixes.list` gives it), when there is one. */
	mix(id: number): MixInfo | undefined {
		return this.mixes.find((m) => m.id === id)
	}

	/** Whether the channel at this position of the mix is muted. */
	stripMuted(mix: number, channel: number): boolean {
		return this.mix(mix)?.channels.find((c) => c.channel === channel)?.muted === true
	}

	stripIn(mix: number, channel: number): boolean {
		return this.mix(mix)?.channels.find((c) => c.channel === channel)?.in === true
	}

	liveDestinations(): number {
		return this.streaming.destinations.filter((d) => d.live).length
	}

	/** One of the network outputs, by the name `lan.output` takes. */
	output(name: string): LanOutputInfo | undefined {
		return this.lan.outputs.find((o) => o.name === name)
	}

	/** A signature of what the scene keys depend on. */
	obsSignature(): string {
		return this.obs.scenes.join('\u0000')
	}

	mixSignature(): string {
		return this.mixes
			.map((m) => `${m.id}|${m.name}|${m.channels.map((c) => `${c.channel}:${c.name}`).join(',')}`)
			.join(';')
	}

	compositionSignature(): string {
		return this.compositions.map((c) => `${c.id}|${c.name}|${c.colour}`).join(';')
	}

	destinationSignature(): string {
		return this.streaming.destinations.map((d) => `${d.index}|${d.name}`).join(';')
	}

	pad(bank: number, pad: number): PadEntry | undefined {
		return this.pads.get(ConsoleModel.key(bank > 0 ? bank : this.bank, pad))
	}

	channel(number: number): ChannelInfo | undefined {
		return this.channels.get(number)
	}

	/** A signature of what the pad presets depend on: bank and colour of each slot. */
	padLayoutSignature(): string {
		const parts: string[] = [String(this.bank)]
		for (let pad = 1; pad <= PAD_COUNT; pad++) parts.push(String(this.pad(0, pad)?.colour ?? '-'))
		return parts.join(',')
	}

	channelSignature(): string {
		return [...this.channels.values()]
			.map((c) => `${c.channel}|${c.virtual ? 1 : 0}|${channelDisplayName(c)}`)
			.join(';')
	}

	linkText(): string {
		if (this.link === 'ok') return this.connectionState || 'connected'
		return { connecting: 'connecting', bad_token: 'bad token', unreachable: 'unreachable' }[this.link]
	}

	variables(): VariableMap {
		const values: VariableMap = {
			console_name: this.consoleName || this.device,
			console_model: this.device,
			firmware: this.firmware,
			show_name: this.show,
			connection_state: this.linkText(),
			recorder_state: this.recorder.state,
			recorder_elapsed: formatClock(this.recorder.elapsed_ms),
			recorder_remaining:
				this.recorder.remaining_s === null || this.recorder.remaining_s === undefined
					? ''
					: formatClock(this.recorder.remaining_s * 1000),
			bank_current: this.bank,
			obs_state: this.obs.state,
			obs_program: this.obs.program ?? '',
			obs_preview: this.obs.preview ?? '',
			obs_studio: this.obs.studio ? 'STUDIO' : '',
			onair_state: this.streaming.state,
			onair_code: this.streaming.code,
			onair_live: this.liveDestinations(),
			share_state: this.lan.sharing ? 'ON' : 'OFF',
			share_address: this.output('http')?.address ?? '',
		}
		for (let n = 1; n <= MIX_VARIABLES; n++) values[`mix_${n}_name`] = this.mixes[n - 1]?.name ?? ''
		for (let n = 1; n <= CHANNEL_COUNT; n++) {
			const channel = this.channels.get(n)
			values[`channel_${n}_name`] = channel ? channelDisplayName(channel) : ''
			values[`channel_${n}_label`] = channel?.label ?? ''
			values[`channel_${n}_muted`] = channel ? (channel.muted ? 'MUTED' : 'ON') : ''
			values[`channel_${n}_listening`] = channel ? (channel.listening ? 'LISTEN' : '') : ''
			values[`channel_${n}_level`] = channel ? Math.round(channel.level * 100) : 0
		}
		for (let pad = 1; pad <= PAD_COUNT; pad++) values[`pad_${pad}_name`] = this.pad(0, pad)?.name ?? ''
		return values
	}
}

export type Change =
	| 'connection'
	| 'channel'
	| 'pad'
	| 'pad_layout'
	| 'bank'
	| 'recorder'
	| 'meters'
	| 'obs'
	| 'streaming'
	| 'lan'
	| 'mixes'
