import { describe, expect, it } from 'vitest'
import { encodeRequest, padColour, parseIncoming, socketUrl } from '../src/protocol.js'

describe('encodeRequest', () => {
	it('builds a JSON-RPC 2.0 request', () => {
		expect(JSON.parse(encodeRequest(7, 'channel.mute', { channel: 3, muted: true }))).toEqual({
			jsonrpc: '2.0',
			id: 7,
			method: 'channel.mute',
			params: { channel: 3, muted: true },
		})
	})

	it('leaves params out when there are none', () => {
		expect(JSON.parse(encodeRequest(1, 'state.get'))).toEqual({ jsonrpc: '2.0', id: 1, method: 'state.get' })
	})

	it('adds the console as a number or a name, and nothing for none', () => {
		expect(JSON.parse(encodeRequest(1, 'state.get', undefined, 2)).params).toEqual({ console: 2 })
		expect(JSON.parse(encodeRequest(1, 'pad.press', { bank: 1, pad: 2 }, 'Studio')).params).toEqual({
			bank: 1,
			pad: 2,
			console: 'Studio',
		})
		expect(JSON.parse(encodeRequest(1, 'state.get', undefined, null))).not.toHaveProperty('params')
		expect(JSON.parse(encodeRequest(1, 'state.get', undefined, ''))).not.toHaveProperty('params')
	})

	it('keeps each line a single frame', () => {
		expect(encodeRequest(1, 'sound.play', { name: 'a\nb' })).not.toContain('\n')
	})
})

describe('parseIncoming', () => {
	it('reads a result', () => {
		expect(parseIncoming('{"jsonrpc":"2.0","id":4,"result":{"ok":true}}')).toEqual({
			kind: 'result',
			id: 4,
			result: { ok: true },
		})
	})

	it('reads an error with its stable code', () => {
		expect(
			parseIncoming(
				'{"jsonrpc":"2.0","id":2,"error":{"code":-32001,"message":"channel 42 does not exist","data":{"code":"unknown_channel"}}}',
			),
		).toEqual({
			kind: 'error',
			id: 2,
			error: { code: -32001, message: 'channel 42 does not exist', dataCode: 'unknown_channel' },
		})
	})

	it('reads an event notification', () => {
		const message = parseIncoming(
			'{"jsonrpc":"2.0","method":"event","params":{"topic":"bank","bank":3,"console":"Studio"}}',
		)
		expect(message).toEqual({ kind: 'event', event: { topic: 'bank', bank: 3, console: 'Studio' } })
	})

	it('refuses what is not an answer or a known event', () => {
		expect(parseIncoming('nope')).toEqual({ kind: 'invalid' })
		expect(parseIncoming('[1]')).toEqual({ kind: 'invalid' })
		expect(parseIncoming('{"method":"event","params":{"topic":"other"}}')).toEqual({ kind: 'invalid' })
		expect(parseIncoming('{"jsonrpc":"2.0","method":"hello"}')).toEqual({ kind: 'invalid' })
	})
})

describe('socketUrl', () => {
	it('puts the token in the query, escaped', () => {
		expect(socketUrl('127.0.0.1', 9171, 'a b&c')).toBe('ws://127.0.0.1:9171/?token=a%20b%26c')
	})

	it('brackets an IPv6 address', () => {
		expect(socketUrl('::1', 9171, 't')).toBe('ws://[::1]:9171/?token=t')
	})
})

describe('padColour', () => {
	it('maps the palette index and falls back to grey', () => {
		expect(padColour(0)).toBe(0xdd1919)
		expect(padColour(11)).toBe(0xff00e5)
		expect(padColour(12)).toBe(0x5a5a64)
		expect(padColour(null)).toBe(0x5a5a64)
	})
})
