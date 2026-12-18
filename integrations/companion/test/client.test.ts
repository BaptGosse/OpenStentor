import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { Client, type Link } from '../src/client.js'
import { FakeSocket } from './helpers.js'

let sockets: FakeSocket[]
let links: [Link, string][]

function makeClient(extra: Partial<ConstructorParameters<typeof Client>[0]> = {}): Client {
	const client = new Client({
		host: '127.0.0.1',
		port: 9171,
		token: 'secret',
		createSocket: (url) => {
			const socket = new FakeSocket(url)
			sockets.push(socket)
			return socket
		},
		backoffMs: { initial: 1000, max: 8000 },
		requestTimeoutMs: 5000,
		keepaliveMs: 10_000,
		...extra,
	})
	client.on('link', (link, detail) => links.push([link, detail]))
	return client
}

async function openAndSubscribe(socket: FakeSocket): Promise<void> {
	socket.emit('open')
	await vi.advanceTimersByTimeAsync(0)
	const subscribe = socket.requests().find((r) => r.method === 'events.subscribe')
	if (!subscribe) throw new Error('no subscription was sent')
	socket.answer(subscribe.id, { subscribed: true })
	await vi.advanceTimersByTimeAsync(0)
}

beforeEach(() => {
	vi.useFakeTimers()
	sockets = []
	links = []
})

afterEach(() => {
	vi.useRealTimers()
})

describe('Client', () => {
	it('connects with the token in the URL and subscribes to every topic but the meters', async () => {
		const client = makeClient()
		client.start()
		expect(sockets[0].url).toBe('ws://127.0.0.1:9171/?token=secret')
		await openAndSubscribe(sockets[0])
		const subscribe = sockets[0].requests()[0]
		expect(subscribe.method).toBe('events.subscribe')
		expect(subscribe.params).toEqual({
			topics: ['connection', 'channel', 'pad', 'bank', 'recorder', 'obs', 'streaming', 'lan', 'mixes'],
		})
		expect(links.at(-1)).toEqual(['open', ''])
		client.stop()
	})

	it('falls back to the topics of the console for an application that does not know the others', async () => {
		const client = makeClient()
		client.start()
		sockets[0].emit('open')
		await vi.advanceTimersByTimeAsync(0)
		sockets[0].fail(sockets[0].requests()[0].id, -32602, 'invalid_params')
		await vi.advanceTimersByTimeAsync(0)
		const second = sockets[0].requests()[1]
		expect(second.params).toEqual({ topics: ['connection', 'channel', 'pad', 'bank', 'recorder'] })
		sockets[0].answer(second.id, { subscribed: true })
		await vi.advanceTimersByTimeAsync(0)
		expect(links.at(-1)).toEqual(['open', ''])
		client.stop()
	})

	it('asks for meters at the chosen rate, and names the console in every request', async () => {
		const client = makeClient({ metersHz: 40, console: 2 })
		client.start()
		await openAndSubscribe(sockets[0])
		const subscribe = sockets[0].requests()[0]
		expect(subscribe.params).toMatchObject({ meters_hz: 30, console: 2 })
		expect((subscribe.params as { topics: string[] }).topics).toContain('meters')
		client.stop()
	})

	it('resolves a call with its result and rejects it with the API error', async () => {
		const client = makeClient()
		client.start()
		await openAndSubscribe(sockets[0])
		const good = client.call('state.get')
		const bad = client.call('channel.mute', { channel: 42, muted: true })
		const [first, second] = sockets[0].requests().slice(1)
		sockets[0].answer(first.id, { ok: 1 })
		sockets[0].fail(second.id, -32001, 'unknown_channel', 'channel 42 does not exist')
		await expect(good).resolves.toEqual({ ok: 1 })
		await expect(bad).rejects.toMatchObject({ dataCode: 'unknown_channel', code: -32001 })
		client.stop()
	})

	it('times a call out', async () => {
		const client = makeClient()
		client.start()
		await openAndSubscribe(sockets[0])
		const call = client.call('state.get')
		const settled = expect(call).rejects.toThrow('timed out')
		await vi.advanceTimersByTimeAsync(5000)
		await settled
		client.stop()
	})

	it('refuses a call while it is not connected', async () => {
		const client = makeClient()
		await expect(client.call('state.get')).rejects.toThrow('not connected')
	})

	it('passes events on', async () => {
		const client = makeClient()
		const seen: unknown[] = []
		client.on('event', (event) => seen.push(event))
		client.start()
		await openAndSubscribe(sockets[0])
		sockets[0].event({ topic: 'bank', bank: 4 })
		expect(seen).toEqual([{ topic: 'bank', bank: 4 }])
		client.stop()
	})

	it('reconnects with a doubling delay that stops at the maximum', async () => {
		const client = makeClient()
		client.start()
		for (const wait of [1000, 2000, 4000, 8000, 8000]) {
			const before = sockets.length
			sockets.at(-1)?.emit('close', 1006)
			await vi.advanceTimersByTimeAsync(wait - 1)
			expect(sockets.length).toBe(before)
			await vi.advanceTimersByTimeAsync(1)
			expect(sockets.length).toBe(before + 1)
		}
		expect(links.filter(([link]) => link === 'unreachable')).toHaveLength(5)
		client.stop()
	})

	it('starts again from the short delay after a good connection', async () => {
		const client = makeClient()
		client.start()
		sockets[0].emit('close', 1006)
		await vi.advanceTimersByTimeAsync(1000)
		sockets[1].emit('close', 1006)
		await vi.advanceTimersByTimeAsync(2000)
		await openAndSubscribe(sockets[2])
		sockets[2].emit('close', 1006)
		await vi.advanceTimersByTimeAsync(999)
		expect(sockets).toHaveLength(3)
		await vi.advanceTimersByTimeAsync(1)
		expect(sockets).toHaveLength(4)
		client.stop()
	})

	it('reports a refused token apart from an unreachable application', async () => {
		const client = makeClient()
		client.start()
		sockets[0].emit('rejected', 401)
		sockets[0].emit('close', 1006)
		expect(links.at(-1)?.[0]).toBe('bad_token')
		await vi.advanceTimersByTimeAsync(1000)
		sockets[1].emit('error', new Error('connect ECONNREFUSED'))
		sockets[1].emit('close', 1006)
		expect(links.at(-1)).toEqual(['unreachable', 'connect ECONNREFUSED'])
		await vi.advanceTimersByTimeAsync(2000)
		sockets[2].emit('rejected', 403)
		sockets[2].emit('close', 1006)
		expect(links.at(-1)?.[0]).toBe('unreachable')
		client.stop()
	})

	it('fails the calls that wait when the socket closes', async () => {
		const client = makeClient()
		client.start()
		await openAndSubscribe(sockets[0])
		const call = client.call('state.get')
		const settled = expect(call).rejects.toThrow('connection closed')
		sockets[0].emit('close', 1006)
		await settled
		client.stop()
	})

	it('drops a connection that stops answering the keepalive, then reconnects', async () => {
		const client = makeClient()
		client.start()
		await openAndSubscribe(sockets[0])
		await vi.advanceTimersByTimeAsync(10_000)
		expect(sockets[0].requests().at(-1)?.method).toBe('api.version')
		await vi.advanceTimersByTimeAsync(5000)
		expect(sockets[0].closed).toBe(true)
		expect(links.at(-1)?.[0]).toBe('unreachable')
		await vi.advanceTimersByTimeAsync(1000)
		expect(sockets).toHaveLength(2)
		client.stop()
	})

	it('keeps a connection that answers the keepalive', async () => {
		const client = makeClient()
		client.start()
		await openAndSubscribe(sockets[0])
		for (let i = 0; i < 3; i++) {
			await vi.advanceTimersByTimeAsync(10_000)
			const ping = sockets[0].requests().at(-1)
			if (!ping) throw new Error('no ping')
			sockets[0].answer(ping.id, { api_version: 1 })
		}
		expect(sockets[0].closed).toBe(false)
		expect(sockets).toHaveLength(1)
		client.stop()
	})

	it('does not reconnect once stopped, and closes the socket', async () => {
		const client = makeClient()
		client.start()
		await openAndSubscribe(sockets[0])
		client.stop()
		expect(sockets[0].closed).toBe(true)
		await vi.advanceTimersByTimeAsync(60_000)
		expect(sockets).toHaveLength(1)
	})

	it('ignores late messages from a socket it has replaced', async () => {
		const client = makeClient()
		const seen: unknown[] = []
		client.on('event', (event) => seen.push(event))
		client.start()
		sockets[0].emit('close', 1006)
		await vi.advanceTimersByTimeAsync(1000)
		sockets[0].event({ topic: 'bank', bank: 1 })
		expect(seen).toEqual([])
		client.stop()
	})
})
