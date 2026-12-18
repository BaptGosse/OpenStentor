import type {
	ApiEvent,
	ChannelInfo,
	ConsoleEntry,
	MeterInfo,
	PadListEntry,
	PadSlotInfo,
	RecorderInfo,
	RecordingEntry,
	StateInfo,
} from './protocol.js'

export const CHANNEL_COUNT = 9
export const PAD_COUNT = 8
export const BANK_COUNT = 8
export const METER_FLOOR_DB = -120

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
		}
		return changed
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
		}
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

export type Change = 'connection' | 'channel' | 'pad' | 'pad_layout' | 'bank' | 'recorder' | 'meters'
