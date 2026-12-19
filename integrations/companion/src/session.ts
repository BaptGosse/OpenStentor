import { EventEmitter } from 'node:events'
import { Client, type ClientOptions, type Link } from './client.js'
import type {
	ApiEvent,
	ConsoleEntry,
	LanInfo,
	CompositionsInfo,
	MixesInfo,
	ObsInfo,
	PadListEntry,
	RecordingEntry,
	StateInfo,
	StreamingInfo,
} from './protocol.js'
import { ConsoleModel, type Change, type LinkState } from './state.js'

export type SessionChange = Change | 'link' | 'recordings' | 'refreshed'

export interface SessionEvents {
	changed: [changes: Set<SessionChange>]
	log: [level: 'debug' | 'info' | 'warn' | 'error', message: string]
}

const REFRESH_DELAY_MS = 250

function linkState(link: Link): LinkState {
	return link === 'open' ? 'ok' : link
}

function asArray<T>(value: unknown): T[] {
	return Array.isArray(value) ? (value as T[]) : []
}

/** A connection to the application plus the model that its answers and events keep up to date. */
export class Session extends EventEmitter<SessionEvents> {
	readonly model = new ConsoleModel()
	readonly client: Client
	linkDetail = ''
	private readonly console: number | null
	private lastEventConsole = ''
	private refreshTimer: ReturnType<typeof setTimeout> | null = null
	private stopped = false

	constructor(options: ClientOptions) {
		super()
		this.console = options.console ?? null
		this.client = new Client(options)
		this.client.on('link', (link, detail) => {
			this.linkDetail = detail
			if (link !== 'open') {
				this.model.clear()
				this.lastEventConsole = ''
			}
			this.model.setLink(linkState(link))
			this.emit('changed', new Set<SessionChange>(['link']))
		})
		this.client.on('ready', () => void this.refresh())
		this.client.on('event', (event) => this.onEvent(event))
	}

	start(): void {
		this.client.start()
	}

	stop(): void {
		this.stopped = true
		if (this.refreshTimer) clearTimeout(this.refreshTimer)
		this.refreshTimer = null
		this.client.stop()
	}

	async call(method: string, params?: Record<string, unknown>): Promise<unknown> {
		return this.client.call(method, params)
	}

	/** Reads everything again: state, pads of every bank, consoles, recordings, OBS, going on air, sharing and mixes. */
	async refresh(): Promise<void> {
		const [state, pads, consoles, recordings, obs, streaming, lan, mixes, compositions] = await Promise.allSettled([
			this.client.call('state.get'),
			this.client.call('pads.list'),
			this.client.call('consoles.list'),
			this.client.call('recordings.list'),
			this.client.call('obs.state'),
			this.client.call('streaming.state'),
			this.client.call('lan.state'),
			this.client.call('mixes.list'),
			this.client.call('compositions.list'),
		])
		if (this.stopped) return
		if (state.status === 'fulfilled') this.model.applyState(state.value as StateInfo)
		else this.emit('log', 'warn', `state.get failed: ${state.reason}`)
		if (pads.status === 'fulfilled') this.model.applyPadList(asArray<PadListEntry>(pads.value))
		if (consoles.status === 'fulfilled') this.model.applyConsoles(asArray<ConsoleEntry>(consoles.value), this.console)
		if (recordings.status === 'fulfilled') {
			const value = recordings.value as { recordings?: RecordingEntry[] } | null
			this.model.recordings = asArray<RecordingEntry>(value?.recordings)
		}
		if (obs.status === 'fulfilled') this.model.obs = obs.value as ObsInfo
		if (streaming.status === 'fulfilled') this.model.streaming = streaming.value as StreamingInfo
		if (lan.status === 'fulfilled') this.model.lan = lan.value as LanInfo
		if (mixes.status === 'fulfilled') this.model.mixes = asArray((mixes.value as MixesInfo | null)?.mixes)
		if (compositions.status === 'fulfilled') {
			this.model.compositions = asArray((compositions.value as CompositionsInfo | null)?.compositions)
		}
		this.emit(
			'changed',
			new Set<SessionChange>([
				'refreshed',
				'connection',
				'channel',
				'pad',
				'pad_layout',
				'bank',
				'recorder',
				'recordings',
				'obs',
				'streaming',
				'lan',
				'mixes',
			]),
		)
	}

	private onEvent(event: ApiEvent): void {
		const from = event.console ?? ''
		if (from !== '' && this.lastEventConsole !== '' && from !== this.lastEventConsole) {
			this.lastEventConsole = from
			void this.refresh()
			return
		}
		if (from !== '') this.lastEventConsole = from
		const previousRecorder = this.model.recorder.state
		const changes: Set<SessionChange> = this.model.applyEvent(event)
		if (event.topic === 'recorder' && previousRecorder === 'recording' && event.state === 'idle') {
			this.refreshLater()
			changes.add('recordings')
		}
		if (changes.has('pad_layout') || event.topic === 'connection') this.refreshLater()
		this.emit('changed', changes)
	}

	private refreshLater(): void {
		if (this.refreshTimer || this.stopped) return
		this.refreshTimer = setTimeout(() => {
			this.refreshTimer = null
			void this.refresh()
		}, REFRESH_DELAY_MS)
	}
}
