import { describe, expect, it, vi } from 'vitest'
import { buildActions, type ActionsSchema } from '../src/actions.js'
import { normaliseConfig } from '../src/config.js'
import type { Env } from '../src/env.js'
import { buildFeedbacks } from '../src/feedbacks.js'
import { buildPresets } from '../src/presets.js'
import type { Session } from '../src/session.js'
import { ConsoleModel } from '../src/state.js'
import { variableDefinitions } from '../src/variables.js'
import { sampleState } from './helpers.js'

function envWith(call = vi.fn().mockResolvedValue({ ok: true })): { env: Env; call: typeof call; model: ConsoleModel } {
	const model = new ConsoleModel()
	model.setLink('ok')
	model.applyState(sampleState())
	const session = { model, call } as unknown as Session
	return { env: { session, label: 'rode' }, call, model }
}

const context = {} as never

async function run(
	actions: ReturnType<typeof buildActions>,
	id: keyof ActionsSchema,
	options: Record<string, unknown>,
): Promise<void> {
	const action = actions[id] as { callback: (e: never, c: never) => unknown } | false | undefined
	if (!action) throw new Error(`no action ${id}`)
	await action.callback({ options } as never, context)
}

describe('actions', () => {
	it('toggles a mute from the state the console reported', async () => {
		const { env, call } = envWith()
		const actions = buildActions(env)
		await run(actions, 'channel_mute', { channel: 2, mode: 'toggle' })
		await run(actions, 'channel_mute', { channel: 1, mode: 'toggle' })
		await run(actions, 'channel_mute', { channel: 1, mode: 'off' })
		expect(call.mock.calls).toEqual([
			['channel.mute', { channel: 2, muted: false }],
			['channel.mute', { channel: 1, muted: true }],
			['channel.mute', { channel: 1, muted: false }],
		])
	})

	it('sets listen, and steps or sets a virtual fader within 0 and 1', async () => {
		const { env, call } = envWith()
		const actions = buildActions(env)
		await run(actions, 'channel_listen', { channel: 1, mode: 'on' })
		await run(actions, 'fader_level_set', { channel: 7, level: 80 })
		await run(actions, 'fader_level_step', { channel: 7, direction: 'up', amount: 70 })
		await run(actions, 'fader_level_step', { channel: 7, direction: 'down', amount: 5 })
		expect(call.mock.calls).toEqual([
			['channel.listen', { channel: 1, on: true }],
			['channel.level', { channel: 7, level: 0.8 }],
			['channel.level', { channel: 7, level: 1 }],
			['channel.level', { channel: 7, level: 0.45 }],
		])
	})

	it('sends the pad edges and resolves bank 0 to the bank shown', async () => {
		const { env, call } = envWith()
		const actions = buildActions(env)
		await run(actions, 'pad_press', { bank: 0, pad: 3 })
		await run(actions, 'pad_hold_down', { bank: 5, pad: 2 })
		await run(actions, 'pad_hold_up', { bank: 5, pad: 2 })
		expect(call.mock.calls).toEqual([
			['pad.press', { bank: 2, pad: 3 }],
			['pad.hold', { bank: 5, pad: 2, down: true }],
			['pad.hold', { bank: 5, pad: 2, down: false }],
		])
	})

	it('selects and steps banks', async () => {
		const { env, call } = envWith()
		const actions = buildActions(env)
		await run(actions, 'bank_select', { bank: 4 })
		await run(actions, 'bank_step', { direction: 'next' })
		await run(actions, 'bank_step', { direction: 'previous' })
		expect(call.mock.calls).toEqual([
			['bank.select', { bank: 4 }],
			['bank.step', { step: 1 }],
			['bank.step', { step: -1 }],
		])
	})

	it('drives the recorder according to its state, and the player', async () => {
		const { env, call, model } = envWith()
		const actions = buildActions(env)
		await run(actions, 'recorder_toggle', {})
		model.recorder.state = 'recording'
		await run(actions, 'recorder_toggle', {})
		model.recorder.state = 'paused'
		await run(actions, 'recorder_toggle', {})
		await run(actions, 'recorder_marker', {})
		await run(actions, 'recorder_stop', {})
		await run(actions, 'recording_play', { uid: '12' })
		await run(actions, 'recording_stop', {})
		expect(call.mock.calls.map((c) => c[0])).toEqual([
			'recorder.start',
			'recorder.pause',
			'recorder.resume',
			'recorder.marker',
			'recorder.stop',
			'recording.play',
			'recording.stop',
		])
		expect(call.mock.calls[5][1]).toEqual({ uid: 12 })
	})

	it('names the method when a call fails', async () => {
		const { env } = envWith(vi.fn().mockRejectedValue(new Error('channel 42 does not exist')))
		await expect(run(buildActions(env), 'channel_mute', { channel: 2, mode: 'on' })).rejects.toThrow(
			'channel.mute: channel 42 does not exist',
		)
	})

	it('only offers virtual faders for levels and physical channels for listen', () => {
		const { env } = envWith()
		const actions = buildActions(env)
		const ids = (id: 'fader_level_set' | 'channel_listen') =>
			((actions[id] as { options: unknown[] }).options[0] as { choices: { id: number }[] }).choices.map((c) => c.id)
		expect(ids('fader_level_set')).toEqual([7, 8, 9])
		expect(ids('channel_listen')).toEqual([1, 2, 3, 4, 5, 6])
	})
})

describe('feedbacks', () => {
	it('answers from the model', () => {
		const { env, model } = envWith()
		const feedbacks = buildFeedbacks(env)
		const run = (id: keyof typeof feedbacks, options: Record<string, unknown>) =>
			(feedbacks[id] as { callback: (e: never, c: never) => unknown }).callback({ options } as never, context)
		expect(run('channel_muted', { channel: 2 })).toBe(true)
		expect(run('channel_muted', { channel: 1 })).toBe(false)
		expect(run('pad_active', { bank: 0, pad: 2 })).toBe(true)
		expect(run('pad_active', { bank: 0, pad: 1 })).toBe(false)
		expect(run('bank_current', { bank: 2 })).toBe(true)
		expect(run('recorder_recording', {})).toBe(false)
		model.recorder.state = 'paused'
		expect(run('recorder_paused', {})).toBe(true)
		expect(run('connected', {})).toBe(true)
		expect(run('pad_colour', { bank: 0, pad: 1 })).toEqual({ bgcolor: 0xffe600, color: 0 })
		expect(run('pad_colour', { bank: 0, pad: 3 })).toEqual({})
	})

	it('draws a level bar from the fader or the meter', () => {
		const { env, model } = envWith()
		model.applyEvent({
			topic: 'meters',
			channels: [{ peak_db: -30, rms_db: -40, clip: false }],
			main: { peak_db: 0, rms_db: 0, clip: true },
		})
		const bar = buildFeedbacks(env).channel_bar as { callback: (e: never, c: never) => { imageBuffer?: string } }
		const first = (source: string, channel = 1) =>
			Buffer.from(
				bar.callback({ options: { channel, source }, image: { width: 72, height: 72 } } as never, context)
					.imageBuffer ?? '',
				'base64',
			)
		expect(first('peak')).toHaveLength(first('fader').length)
		expect(first('peak').equals(first('rms'))).toBe(false)
		expect(first('peak', 0).equals(first('peak', 1))).toBe(false)
	})
})

describe('presets and variables', () => {
	it('only uses actions, feedbacks and variables that exist', () => {
		const { env } = envWith()
		const actions = buildActions(env)
		const feedbacks = buildFeedbacks(env)
		const variables = variableDefinitions()
		const { structure, presets } = buildPresets(env)
		const listed = structure.flatMap((s) =>
			s.definitions.flatMap((d) => (typeof d === 'string' ? [d] : 'presets' in d ? d.presets : [])),
		)
		expect(new Set(listed).size).toBe(listed.length)
		expect(listed.toSorted()).toEqual(Object.keys(presets).toSorted())
		expect(structure.map((s) => s.name)).toEqual(['Channels', 'Pads', 'Recorder', 'Banks', 'Status'])
		for (const preset of Object.values(presets)) {
			if (preset?.type !== 'simple') throw new Error('expected simple presets')
			for (const step of preset.steps) {
				for (const entry of [...step.down, ...step.up, ...(step.rotate_left ?? []), ...(step.rotate_right ?? [])]) {
					expect(actions, entry.actionId).toHaveProperty(entry.actionId)
				}
			}
			for (const feedback of preset.feedbacks)
				expect(feedbacks, feedback.feedbackId).toHaveProperty(feedback.feedbackId)
			for (const [, name] of preset.style.text.matchAll(/\$\(rode:([a-z0-9_]+)\)/g))
				expect(variables, name).toHaveProperty(name)
		}
	})

	it('colours the pad keys with the palette of the console', () => {
		const { env } = envWith()
		const { presets } = buildPresets(env)
		const pad = (id: string) => (presets[id] as { style: { bgcolor: number } }).style.bgcolor
		expect(pad('pad_1')).toBe(0xffe600)
		expect(pad('pad_2')).toBe(0xdd1919)
		expect(pad('pad_3')).toBe(0x5a5a64)
	})

	it('releases a held pad on the button up', () => {
		const { env } = envWith()
		const preset = buildPresets(env).presets.pad_hold_2 as {
			steps: { down: { actionId: string }[]; up: { actionId: string }[] }[]
		}
		expect(preset.steps[0].down[0].actionId).toBe('pad_hold_down')
		expect(preset.steps[0].up[0].actionId).toBe('pad_hold_up')
	})

	it('defines every variable the model produces', () => {
		const { model } = envWith()
		expect(Object.keys(model.variables()).toSorted()).toEqual(Object.keys(variableDefinitions()).toSorted())
	})
})

describe('config', () => {
	it('falls back to the defaults for missing or wrong values', () => {
		expect(normaliseConfig({})).toEqual({ host: '127.0.0.1', port: 9171, console: 0, meters_hz: 5 })
		expect(normaliseConfig({ host: ' 10.0.0.2 ', port: 70000, console: -1, meters_hz: 99 })).toEqual({
			host: '10.0.0.2',
			port: 9171,
			console: 0,
			meters_hz: 30,
		})
		expect(normaliseConfig({ console: 2, meters_hz: 0 })).toMatchObject({ console: 2, meters_hz: 0 })
	})
})
