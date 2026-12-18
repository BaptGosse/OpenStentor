import type { CompanionActionDefinitions, CompanionInputFieldDropdown, DropdownChoice } from '@companion-module/base'
import type { Env } from './env.js'
import { channelDisplayName, BANK_COUNT, CHANNEL_COUNT, PAD_COUNT, type ConsoleModel } from './state.js'

type Switch = 'on' | 'off' | 'toggle'

export type ActionsSchema = {
	channel_mute: { options: { channel: number; mode: Switch } }
	channel_listen: { options: { channel: number; mode: Switch } }
	fader_level_set: { options: { channel: number; level: number } }
	fader_level_step: { options: { channel: number; direction: 'up' | 'down'; amount: number } }
	pad_press: { options: { bank: number; pad: number } }
	pad_hold_down: { options: { bank: number; pad: number } }
	pad_hold_up: { options: { bank: number; pad: number } }
	bank_select: { options: { bank: number } }
	bank_step: { options: { direction: 'next' | 'previous' } }
	recorder_toggle: { options: Record<string, never> }
	recorder_start: { options: Record<string, never> }
	recorder_pause: { options: Record<string, never> }
	recorder_resume: { options: Record<string, never> }
	recorder_stop: { options: Record<string, never> }
	recorder_marker: { options: Record<string, never> }
	recording_play: { options: { uid: number } }
	recording_pause: { options: Record<string, never> }
	recording_resume: { options: Record<string, never> }
	recording_stop: { options: Record<string, never> }
	sound_play: { options: { name: string } }
	sound_stop: { options: { name: string } }
}

export function channelChoices(model: ConsoleModel, only?: 'physical' | 'virtual'): DropdownChoice[] {
	const choices: DropdownChoice[] = []
	for (let n = 1; n <= CHANNEL_COUNT; n++) {
		const channel = model.channel(n)
		const isVirtual = channel ? channel.virtual : n > 6
		if (only === 'physical' && isVirtual) continue
		if (only === 'virtual' && !isVirtual) continue
		const name = channel ? channelDisplayName(channel) : ''
		const label = channel?.label ?? (isVirtual ? `V${n - 6}` : String(n))
		choices.push({ id: n, label: name && name !== label ? `${n}. ${label} (${name})` : `${n}. ${label}` })
	}
	return choices
}

export function bankChoices(withCurrent: boolean): DropdownChoice[] {
	const choices: DropdownChoice[] = withCurrent ? [{ id: 0, label: 'Bank shown on the console' }] : []
	for (let bank = 1; bank <= BANK_COUNT; bank++) choices.push({ id: bank, label: `Bank ${bank}` })
	return choices
}

export function padChoices(): DropdownChoice[] {
	return Array.from({ length: PAD_COUNT }, (_, i) => ({ id: i + 1, label: `Pad ${i + 1}` }))
}

const SWITCH_CHOICES: DropdownChoice[] = [
	{ id: 'toggle', label: 'Toggle' },
	{ id: 'on', label: 'On' },
	{ id: 'off', label: 'Off' },
]

function channelField(model: ConsoleModel, only?: 'physical' | 'virtual'): CompanionInputFieldDropdown<'channel'> {
	const choices = channelChoices(model, only)
	return { id: 'channel', type: 'dropdown', label: 'Channel', choices, default: choices[0]?.id ?? 1 }
}

function padFields(): [CompanionInputFieldDropdown<'bank'>, CompanionInputFieldDropdown<'pad'>] {
	return [
		{ id: 'bank', type: 'dropdown', label: 'Bank', choices: bankChoices(true), default: 0 },
		{ id: 'pad', type: 'dropdown', label: 'Pad', choices: padChoices(), default: 1 },
	]
}

function resolveBank(env: Env, bank: number): number {
	return bank > 0 ? bank : env.session.model.bank
}

function resolveSwitch(mode: Switch, current: boolean | undefined): boolean {
	return mode === 'toggle' ? !current : mode === 'on'
}

export function buildActions(env: Env): CompanionActionDefinitions<ActionsSchema> {
	const { session } = env
	const model = session.model
	const send = async (method: string, params?: Record<string, unknown>): Promise<void> => {
		try {
			await session.call(method, params)
		} catch (error) {
			throw new Error(`${method}: ${error instanceof Error ? error.message : String(error)}`, { cause: error })
		}
	}
	const recording: Record<string, { name: string; method: string }> = {
		recorder_start: { name: 'Recorder: start', method: 'recorder.start' },
		recorder_pause: { name: 'Recorder: pause', method: 'recorder.pause' },
		recorder_resume: { name: 'Recorder: resume', method: 'recorder.resume' },
		recorder_stop: { name: 'Recorder: stop', method: 'recorder.stop' },
		recorder_marker: { name: 'Recorder: add a marker', method: 'recorder.marker' },
		recording_pause: { name: 'Recording player: pause', method: 'recording.pause' },
		recording_resume: { name: 'Recording player: resume', method: 'recording.resume' },
		recording_stop: { name: 'Recording player: stop', method: 'recording.stop' },
	}
	const simple = (id: keyof typeof recording) => ({
		name: recording[id].name,
		options: [],
		callback: async () => send(recording[id].method),
	})
	const uids = model.recordings.filter((r) => r.uid !== null)
	const recordingChoices: DropdownChoice[] = uids.map((r) => ({ id: r.uid as number, label: r.name }))

	return {
		channel_mute: {
			name: 'Channel: mute',
			options: [
				channelField(model),
				{ id: 'mode', type: 'dropdown', label: 'Mute', choices: SWITCH_CHOICES, default: 'toggle' },
			],
			callback: async ({ options }) =>
				send('channel.mute', {
					channel: options.channel,
					muted: resolveSwitch(options.mode, model.channel(options.channel)?.muted),
				}),
		},
		channel_listen: {
			name: 'Channel: listen (physical channels)',
			options: [
				channelField(model, 'physical'),
				{ id: 'mode', type: 'dropdown', label: 'Listen', choices: SWITCH_CHOICES, default: 'toggle' },
			],
			callback: async ({ options }) =>
				send('channel.listen', {
					channel: options.channel,
					on: resolveSwitch(options.mode, model.channel(options.channel)?.listening),
				}),
		},
		fader_level_set: {
			name: 'Virtual fader: set the level',
			options: [
				channelField(model, 'virtual'),
				{ id: 'level', type: 'number', label: 'Level (percent)', min: 0, max: 100, default: 75, clampValues: true },
			],
			callback: async ({ options }) =>
				send('channel.level', { channel: options.channel, level: clamp(options.level / 100) }),
		},
		fader_level_step: {
			name: 'Virtual fader: step up or down',
			options: [
				channelField(model, 'virtual'),
				{
					id: 'direction',
					type: 'dropdown',
					label: 'Direction',
					choices: [
						{ id: 'up', label: 'Up' },
						{ id: 'down', label: 'Down' },
					],
					default: 'up',
				},
				{ id: 'amount', type: 'number', label: 'Step (percent)', min: 1, max: 100, default: 5, clampValues: true },
			],
			callback: async ({ options }) => {
				const current = model.channel(options.channel)?.level
				if (current === undefined) throw new Error('the level of this channel is not known yet')
				const delta = (options.direction === 'up' ? 1 : -1) * (options.amount / 100)
				await send('channel.level', { channel: options.channel, level: clamp(current + delta) })
			},
		},
		pad_press: {
			name: 'Pad: press',
			options: padFields(),
			callback: async ({ options }) => send('pad.press', { bank: resolveBank(env, options.bank), pad: options.pad }),
		},
		pad_hold_down: {
			name: 'Pad: hold (button down)',
			description:
				'For pads that play only while held. Put this on the button down, and "Pad: hold (button up)" on the button up.',
			options: padFields(),
			callback: async ({ options }) =>
				send('pad.hold', { bank: resolveBank(env, options.bank), pad: options.pad, down: true }),
		},
		pad_hold_up: {
			name: 'Pad: hold (button up)',
			options: padFields(),
			callback: async ({ options }) =>
				send('pad.hold', { bank: resolveBank(env, options.bank), pad: options.pad, down: false }),
		},
		bank_select: {
			name: 'Pad bank: select',
			options: [{ id: 'bank', type: 'dropdown', label: 'Bank', choices: bankChoices(false), default: 1 }],
			callback: async ({ options }) => send('bank.select', { bank: options.bank }),
		},
		bank_step: {
			name: 'Pad bank: next or previous',
			options: [
				{
					id: 'direction',
					type: 'dropdown',
					label: 'Direction',
					choices: [
						{ id: 'next', label: 'Next' },
						{ id: 'previous', label: 'Previous' },
					],
					default: 'next',
				},
			],
			callback: async ({ options }) => send('bank.step', { step: options.direction === 'next' ? 1 : -1 }),
		},
		recorder_toggle: {
			name: 'Recorder: start, pause or resume',
			description: 'Starts when idle, pauses while recording, resumes when paused.',
			options: [],
			callback: async () => {
				const state = model.recorder.state
				if (state === 'recording') return send('recorder.pause')
				if (state === 'paused') return send('recorder.resume')
				return send('recorder.start')
			},
		},
		recorder_start: simple('recorder_start'),
		recorder_pause: simple('recorder_pause'),
		recorder_resume: simple('recorder_resume'),
		recorder_stop: simple('recorder_stop'),
		recorder_marker: simple('recorder_marker'),
		recording_play: {
			name: 'Recording player: play a recording of the card',
			options: [
				{
					id: 'uid',
					type: 'dropdown',
					label: 'Recording (number from the card)',
					choices: recordingChoices,
					default: recordingChoices[0]?.id ?? 0,
					allowCustom: true,
				},
			],
			callback: async ({ options }) => send('recording.play', { uid: Number(options.uid) }),
		},
		recording_pause: simple('recording_pause'),
		recording_resume: simple('recording_resume'),
		recording_stop: simple('recording_stop'),
		sound_play: {
			name: 'Soundboard of this computer: play a tile',
			options: [{ id: 'name', type: 'textinput', label: 'Tile name', default: '' }],
			callback: async ({ options }) => send('sound.play', { name: options.name }),
		},
		sound_stop: {
			name: 'Soundboard of this computer: stop a tile (all when empty)',
			options: [{ id: 'name', type: 'textinput', label: 'Tile name', default: '' }],
			callback: async ({ options }) => send('sound.stop', options.name ? { name: options.name } : {}),
		},
	}
}

function clamp(value: number): number {
	return Math.min(1, Math.max(0, Math.round(value * 1000) / 1000))
}
