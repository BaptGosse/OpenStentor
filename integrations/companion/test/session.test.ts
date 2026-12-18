import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { Session, type SessionChange } from '../src/session.js'
import { FakeSocket, sampleState } from './helpers.js'

let sockets: FakeSocket[]

function makeSession(): Session {
	return new Session({
		host: '127.0.0.1',
		port: 9171,
		token: 't',
		console: null,
		createSocket: (url) => {
			const socket = new FakeSocket(url)
			sockets.push(socket)
			return socket
		},
	})
}

async function answerAll(socket: FakeSocket, from: number): Promise<void> {
	for (const request of socket.requests().slice(from)) {
		const results: Record<string, unknown> = {
			'events.subscribe': { subscribed: true },
			'state.get': sampleState(),
			'pads.list': [{ bank: 1, pad: 1, kind: 'sound', name: 'Intro', active: false, file: '' }],
			'consoles.list': [{ number: 1, name: 'Studio', model: 'Pro II', state: 'connected', shown: true }],
			'recordings.list': { volumes: [], recorder: {}, recordings: [{ uid: 12, name: 'Take 1', duration_s: 3 }] },
		}
		socket.answer(request.id, results[request.method])
	}
	await vi.advanceTimersByTimeAsync(0)
}

async function connected(session: Session): Promise<FakeSocket> {
	session.start()
	const socket = sockets[0]
	socket.emit('open')
	await vi.advanceTimersByTimeAsync(0)
	await answerAll(socket, 0)
	await answerAll(
		socket,
		socket.requests().findIndex((r) => r.method === 'state.get'),
	)
	return socket
}

beforeEach(() => {
	vi.useFakeTimers()
	sockets = []
})

afterEach(() => {
	vi.useRealTimers()
})

describe('Session', () => {
	it('reads the whole state once subscribed', async () => {
		const session = makeSession()
		await connected(session)
		const model = session.model
		expect(model.link).toBe('ok')
		expect(model.consoleName).toBe('Studio')
		expect(model.channel(1)?.title).toBe('Alice')
		expect(model.pad(1, 1)?.name).toBe('Intro')
		expect(model.pad(0, 2)?.name).toBe('Horn')
		expect(model.recordings).toEqual([{ uid: 12, name: 'Take 1', duration_s: 3 }])
		session.stop()
	})

	it('applies events and says what changed', async () => {
		const session = makeSession()
		const socket = await connected(session)
		const seen: Set<SessionChange>[] = []
		session.on('changed', (changes) => seen.push(changes))
		socket.event({
			topic: 'channel',
			console: 'Studio',
			channel: 1,
			label: '1',
			name: 'Combo 1',
			title: 'Alice',
			virtual: false,
			muted: true,
			listening: false,
			level: 0.5,
		})
		expect(session.model.channel(1)?.muted).toBe(true)
		expect(seen.at(-1)?.has('channel')).toBe(true)
		session.stop()
	})

	it('reads again when a bank change shows other pads', async () => {
		const session = makeSession()
		const socket = await connected(session)
		const before = socket.requests().filter((r) => r.method === 'state.get').length
		socket.event({ topic: 'bank', console: 'Studio', bank: 3 })
		await vi.advanceTimersByTimeAsync(300)
		expect(socket.requests().filter((r) => r.method === 'state.get').length).toBe(before + 1)
		session.stop()
	})

	it('reads everything again when the events come from another console', async () => {
		const session = makeSession()
		const socket = await connected(session)
		socket.event({ topic: 'bank', console: 'Studio', bank: 2 })
		const before = socket.requests().filter((r) => r.method === 'consoles.list').length
		socket.event({ topic: 'bank', console: 'Duo', bank: 1 })
		await vi.advanceTimersByTimeAsync(0)
		expect(socket.requests().filter((r) => r.method === 'consoles.list').length).toBe(before + 1)
		session.stop()
	})

	it('forgets the console when the link drops, and says why', async () => {
		const session = makeSession()
		const socket = await connected(session)
		socket.emit('rejected', 401)
		socket.emit('close', 1006)
		expect(session.model.link).toBe('bad_token')
		expect(session.model.channels.size).toBe(0)
		expect(session.model.consoleConnected).toBe(false)
		session.stop()
	})
})
