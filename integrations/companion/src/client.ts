import { EventEmitter } from 'node:events'
import { WebSocket, type RawData } from 'ws'
import {
	encodeRequest,
	parseIncoming,
	socketUrl,
	type ApiErrorInfo,
	type ApiEvent,
	type Params,
	type Topic,
} from './protocol.js'

export interface SocketLike {
	send(data: string): void
	close(): void
	on(event: 'open', listener: () => void): this
	on(event: 'message', listener: (text: string) => void): this
	on(event: 'close', listener: (code: number) => void): this
	on(event: 'error', listener: (error: Error) => void): this
	on(event: 'rejected', listener: (status: number) => void): this
}

export type SocketFactory = (url: string) => SocketLike

function rawText(data: RawData): string {
	if (Array.isArray(data)) return Buffer.concat(data).toString('utf8')
	return Buffer.from(data as ArrayBuffer).toString('utf8')
}

/** Adapts `ws` to what the client needs, and reports the HTTP status of a refused handshake. */
export class WsSocket extends EventEmitter implements SocketLike {
	private readonly socket: WebSocket

	constructor(url: string) {
		super()
		this.socket = new WebSocket(url, { handshakeTimeout: 8000 })
		this.socket.on('open', () => this.emit('open'))
		this.socket.on('message', (data, isBinary) => {
			if (!isBinary) this.emit('message', rawText(data))
		})
		this.socket.on('close', (code) => this.emit('close', code))
		this.socket.on('error', (error) => this.emit('error', error))
		this.socket.on('unexpected-response', (_request, response) => {
			this.emit('rejected', response.statusCode ?? 0)
			response.resume()
			this.socket.terminate()
		})
	}

	send(data: string): void {
		this.socket.send(data)
	}

	close(): void {
		this.socket.terminate()
	}
}

export const wsSocketFactory: SocketFactory = (url) => new WsSocket(url)

export type Link = 'connecting' | 'open' | 'bad_token' | 'unreachable'

export class ApiError extends Error {
	readonly code: number
	readonly dataCode?: string

	constructor(info: ApiErrorInfo) {
		super(info.message)
		this.name = 'ApiError'
		this.code = info.code
		this.dataCode = info.dataCode
	}
}

export interface ClientOptions {
	host: string
	port: number
	token: string
	console?: number | null
	metersHz?: number
	createSocket?: SocketFactory
	backoffMs?: { initial: number; max: number }
	requestTimeoutMs?: number
	keepaliveMs?: number
}

export interface ClientEvents {
	link: [link: Link, detail: string]
	event: [event: ApiEvent]
	ready: []
}

interface Pending {
	resolve: (value: unknown) => void
	reject: (error: Error) => void
	timer: ReturnType<typeof setTimeout>
}

const CONSOLE_TOPICS: Topic[] = ['connection', 'channel', 'pad', 'bank', 'recorder']
const TOPICS: Topic[] = [...CONSOLE_TOPICS, 'obs', 'streaming', 'lan', 'mixes']

/** One WebSocket to the application: requests with answers, events, and reconnection with backoff. */
export class Client extends EventEmitter<ClientEvents> {
	private readonly options: Required<Omit<ClientOptions, 'console'>> & { console: number | null }
	private socket: SocketLike | null = null
	private nextId = 1
	private pending = new Map<number, Pending>()
	private retry: ReturnType<typeof setTimeout> | null = null
	private keepalive: ReturnType<typeof setInterval> | null = null
	private delay: number
	private running = false
	private rejectedStatus: number | null = null
	private opened = false

	constructor(options: ClientOptions) {
		super()
		this.options = {
			createSocket: wsSocketFactory,
			backoffMs: { initial: 1000, max: 30000 },
			requestTimeoutMs: 10000,
			keepaliveMs: 15000,
			metersHz: 0,
			...options,
			console: options.console ?? null,
		}
		this.delay = this.options.backoffMs.initial
	}

	get isOpen(): boolean {
		return this.opened
	}

	start(): void {
		if (this.running) return
		this.running = true
		this.connect()
	}

	stop(): void {
		this.running = false
		if (this.retry) clearTimeout(this.retry)
		this.retry = null
		this.dropSocket()
		this.failPending(new Error('closed'))
	}

	/** Sends a request and resolves with its result; a console number from the options is added. */
	async call(method: string, params?: Params): Promise<unknown> {
		const socket = this.socket
		if (!socket || !this.opened) throw new Error('not connected')
		const id = this.nextId++
		return new Promise((resolve, reject) => {
			const timer = setTimeout(() => {
				this.pending.delete(id)
				reject(new Error(`${method} timed out`))
				if (method === 'api.version') this.lost()
			}, this.options.requestTimeoutMs)
			this.pending.set(id, { resolve, reject, timer })
			try {
				socket.send(encodeRequest(id, method, params, this.options.console))
			} catch (error) {
				clearTimeout(timer)
				this.pending.delete(id)
				reject(error instanceof Error ? error : new Error(String(error)))
			}
		})
	}

	private connect(): void {
		if (!this.running) return
		this.rejectedStatus = null
		this.opened = false
		this.emit('link', 'connecting', '')
		let socket: SocketLike
		try {
			socket = this.options.createSocket(socketUrl(this.options.host, this.options.port, this.options.token))
		} catch (error) {
			this.emit('link', 'unreachable', error instanceof Error ? error.message : String(error))
			this.scheduleRetry()
			return
		}
		this.socket = socket
		let lastError = ''
		socket.on('open', () => {
			if (this.socket !== socket) return
			this.opened = true
			this.delay = this.options.backoffMs.initial
			this.startKeepalive()
			void this.subscribe()
		})
		socket.on('message', (text) => {
			if (this.socket === socket) this.receive(text)
		})
		socket.on('rejected', (status) => {
			if (this.socket === socket) this.rejectedStatus = status
		})
		socket.on('error', (error) => {
			lastError = error.message
		})
		socket.on('close', () => {
			if (this.socket !== socket) return
			this.socket = null
			this.opened = false
			this.stopKeepalive()
			this.failPending(new Error('connection closed'))
			if (!this.running) return
			if (this.rejectedStatus === 401) {
				this.emit('link', 'bad_token', 'the token was refused')
			} else if (this.rejectedStatus !== null) {
				this.emit('link', 'unreachable', `the application answered HTTP ${this.rejectedStatus}`)
			} else {
				this.emit('link', 'unreachable', lastError)
			}
			this.scheduleRetry()
		})
	}

	private async subscribe(): Promise<void> {
		try {
			const meters = this.options.metersHz > 0
			const params = (topics: Topic[]): Params => {
				const all: Params = { topics: meters ? [...topics, 'meters'] : topics }
				if (meters) all.meters_hz = Math.min(30, Math.max(1, Math.round(this.options.metersHz)))
				return all
			}
			try {
				await this.call('events.subscribe', params(TOPICS))
			} catch (error) {
				if (!(error instanceof ApiError) || error.dataCode !== 'invalid_params') throw error
				await this.call('events.subscribe', params(CONSOLE_TOPICS))
			}
			this.emit('link', 'open', '')
			this.emit('ready')
		} catch (error) {
			if (this.opened) this.lost(error instanceof Error ? error.message : String(error))
		}
	}

	private receive(text: string): void {
		const message = parseIncoming(text)
		if (message.kind === 'event') {
			this.emit('event', message.event)
		} else if (message.kind === 'result' || message.kind === 'error') {
			if (message.id === null) return
			const pending = this.pending.get(message.id)
			if (!pending) return
			this.pending.delete(message.id)
			clearTimeout(pending.timer)
			if (message.kind === 'result') pending.resolve(message.result)
			else pending.reject(new ApiError(message.error))
		}
	}

	private lost(detail = 'no answer from the application'): void {
		const socket = this.socket
		if (!socket) return
		this.socket = null
		this.opened = false
		this.stopKeepalive()
		socket.close()
		this.failPending(new Error('connection lost'))
		if (!this.running) return
		this.emit('link', 'unreachable', detail)
		this.scheduleRetry()
	}

	private scheduleRetry(): void {
		if (!this.running || this.retry) return
		const wait = this.delay
		this.delay = Math.min(this.options.backoffMs.max, this.delay * 2)
		this.retry = setTimeout(() => {
			this.retry = null
			this.connect()
		}, wait)
	}

	private startKeepalive(): void {
		this.stopKeepalive()
		this.keepalive = setInterval(() => {
			this.call('api.version').catch(() => undefined)
		}, this.options.keepaliveMs)
	}

	private stopKeepalive(): void {
		if (this.keepalive) clearInterval(this.keepalive)
		this.keepalive = null
	}

	private dropSocket(): void {
		this.stopKeepalive()
		const socket = this.socket
		this.socket = null
		this.opened = false
		socket?.close()
	}

	private failPending(error: Error): void {
		for (const [id, pending] of this.pending) {
			clearTimeout(pending.timer)
			pending.reject(error)
			this.pending.delete(id)
		}
	}
}
