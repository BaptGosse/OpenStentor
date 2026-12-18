import {
	combineRgb,
	type CompanionButtonStyleProps,
	type CompanionPresetDefinitions,
	type CompanionPresetSection,
} from '@companion-module/base'
import type { Env } from './env.js'
import type { ModuleSchema } from './main.js'
import { padColour } from './protocol.js'
import { BANK_COUNT, CHANNEL_COUNT, PAD_COUNT } from './state.js'

type Presets = CompanionPresetDefinitions<ModuleSchema>
type Section = CompanionPresetSection<ModuleSchema>

const WHITE = combineRgb(255, 255, 255)
const BLACK = combineRgb(0, 0, 0)
const DARK = combineRgb(24, 24, 30)
const RED = combineRgb(200, 30, 30)
const BLUE = combineRgb(0, 71, 255)
const VIOLET = combineRgb(112, 0, 255)

function style(
	text: string,
	bgcolor = DARK,
	color = WHITE,
	size: CompanionButtonStyleProps['size'] = 'auto',
): CompanionButtonStyleProps {
	return { text, size, color, bgcolor }
}

export function buildPresets(env: Env): { structure: Section[]; presets: Presets } {
	const v = (name: string) => `$(${env.label}:${name})`
	const model = env.session.model
	const presets: Presets = {}
	const channelMute: string[] = []
	const channelListen: string[] = []
	const faders: string[] = []
	const meters: string[] = []
	const pads: string[] = []
	const holds: string[] = []
	const banks: string[] = []
	const recorder: string[] = []
	const player: string[] = []

	for (let n = 1; n <= CHANNEL_COUNT; n++) {
		const id = `channel_mute_${n}`
		channelMute.push(id)
		presets[id] = {
			type: 'simple',
			name: `Mute channel ${n}`,
			keywords: ['mute', 'channel'],
			style: style(`${v(`channel_${n}_name`)}\\n${v(`channel_${n}_muted`)}`),
			steps: [{ down: [{ actionId: 'channel_mute', options: { channel: n, mode: 'toggle' } }], up: [] }],
			feedbacks: [{ feedbackId: 'channel_muted', options: { channel: n }, style: { bgcolor: RED, color: WHITE } }],
		}
		const meter = `channel_meter_${n}`
		meters.push(meter)
		presets[meter] = {
			type: 'simple',
			name: `Level meter of channel ${n}`,
			keywords: ['meter', 'level', 'vu'],
			style: style(`${v(`channel_${n}_name`)}`, DARK, WHITE, '14'),
			steps: [{ down: [{ actionId: 'channel_mute', options: { channel: n, mode: 'toggle' } }], up: [] }],
			feedbacks: [
				{ feedbackId: 'channel_bar', options: { channel: n, source: 'peak' } },
				{ feedbackId: 'channel_muted', options: { channel: n }, style: { bgcolor: RED, color: WHITE } },
			],
		}
	}
	presets.channel_meter_main = {
		type: 'simple',
		name: 'Level meter of the main mix',
		keywords: ['meter', 'level', 'main'],
		style: style('Main', DARK, WHITE, '14'),
		steps: [{ down: [], up: [] }],
		feedbacks: [{ feedbackId: 'channel_bar', options: { channel: 0, source: 'peak' } }],
	}
	meters.push('channel_meter_main')

	for (let n = 1; n <= 6; n++) {
		const id = `channel_listen_${n}`
		channelListen.push(id)
		presets[id] = {
			type: 'simple',
			name: `Listen to channel ${n}`,
			keywords: ['listen', 'channel'],
			style: style(`${v(`channel_${n}_name`)}\\nListen`),
			steps: [{ down: [{ actionId: 'channel_listen', options: { channel: n, mode: 'toggle' } }], up: [] }],
			feedbacks: [{ feedbackId: 'channel_listening', options: { channel: n }, style: { bgcolor: BLUE, color: WHITE } }],
		}
	}

	for (let n = 7; n <= CHANNEL_COUNT; n++) {
		const id = `fader_${n}`
		faders.push(id)
		presets[id] = {
			type: 'simple',
			name: `Virtual fader ${n - 6}: level and mute`,
			keywords: ['fader', 'level', 'virtual'],
			style: style(`${v(`channel_${n}_name`)}\\n${v(`channel_${n}_level`)}%`),
			steps: [
				{
					down: [{ actionId: 'channel_mute', options: { channel: n, mode: 'toggle' } }],
					up: [],
					rotate_left: [{ actionId: 'fader_level_step', options: { channel: n, direction: 'down', amount: 3 } }],
					rotate_right: [{ actionId: 'fader_level_step', options: { channel: n, direction: 'up', amount: 3 } }],
				},
			],
			feedbacks: [
				{ feedbackId: 'channel_bar', options: { channel: n, source: 'fader' } },
				{ feedbackId: 'channel_muted', options: { channel: n }, style: { bgcolor: RED, color: WHITE } },
			],
		}
		for (const [suffix, direction, label] of [
			['up', 'up', '+5%'],
			['down', 'down', '-5%'],
		] as const) {
			const stepId = `fader_${n}_${suffix}`
			faders.push(stepId)
			presets[stepId] = {
				type: 'simple',
				name: `Virtual fader ${n - 6}: ${label}`,
				keywords: ['fader', 'level', 'step'],
				style: style(`${v(`channel_${n}_name`)}\\n${label}`),
				steps: [{ down: [{ actionId: 'fader_level_step', options: { channel: n, direction, amount: 5 } }], up: [] }],
				feedbacks: [],
			}
		}
	}

	const palette = (pad: number) => padColour(model.pad(0, pad)?.colour)
	for (let pad = 1; pad <= PAD_COUNT; pad++) {
		const id = `pad_${pad}`
		pads.push(id)
		presets[id] = {
			type: 'simple',
			name: `Pad ${pad} of the bank shown`,
			keywords: ['pad', 'sound'],
			style: style(v(`pad_${pad}_name`), palette(pad), BLACK, '14'),
			steps: [{ down: [{ actionId: 'pad_press', options: { bank: 0, pad } }], up: [] }],
			feedbacks: [
				{ feedbackId: 'pad_colour', options: { bank: 0, pad } },
				{ feedbackId: 'pad_active', options: { bank: 0, pad }, style: { bgcolor: WHITE, color: BLACK } },
			],
		}
		const hold = `pad_hold_${pad}`
		holds.push(hold)
		presets[hold] = {
			type: 'simple',
			name: `Pad ${pad} played while held`,
			keywords: ['pad', 'hold'],
			style: style(`${v(`pad_${pad}_name`)}\\nhold`, palette(pad), BLACK, '14'),
			steps: [
				{
					down: [{ actionId: 'pad_hold_down', options: { bank: 0, pad } }],
					up: [{ actionId: 'pad_hold_up', options: { bank: 0, pad } }],
				},
			],
			feedbacks: [
				{ feedbackId: 'pad_colour', options: { bank: 0, pad } },
				{ feedbackId: 'pad_active', options: { bank: 0, pad }, style: { bgcolor: WHITE, color: BLACK } },
			],
		}
	}

	for (let bank = 1; bank <= BANK_COUNT; bank++) {
		const id = `bank_${bank}`
		banks.push(id)
		presets[id] = {
			type: 'simple',
			name: `Select bank ${bank}`,
			keywords: ['bank', 'pad'],
			style: style(`Bank\\n${bank}`),
			steps: [{ down: [{ actionId: 'bank_select', options: { bank } }], up: [] }],
			feedbacks: [{ feedbackId: 'bank_current', options: { bank }, style: { bgcolor: VIOLET, color: WHITE } }],
		}
	}
	for (const [id, direction, text] of [
		['bank_next', 'next', 'Bank\\nnext'],
		['bank_previous', 'previous', 'Bank\\nprevious'],
	] as const) {
		banks.push(id)
		presets[id] = {
			type: 'simple',
			name: `${direction === 'next' ? 'Next' : 'Previous'} bank`,
			keywords: ['bank', 'pad'],
			style: style(`${text}\\n${v('bank_current')}`),
			steps: [{ down: [{ actionId: 'bank_step', options: { direction } }], up: [] }],
			feedbacks: [],
		}
	}
	presets.bank_dial = {
		type: 'simple',
		name: 'Bank dial (for a rotary key)',
		keywords: ['bank', 'rotary', 'encoder'],
		style: style(`Bank\\n${v('bank_current')}`),
		steps: [
			{
				down: [],
				up: [],
				rotate_left: [{ actionId: 'bank_step', options: { direction: 'previous' } }],
				rotate_right: [{ actionId: 'bank_step', options: { direction: 'next' } }],
			},
		],
		feedbacks: [],
	}
	banks.push('bank_dial')

	presets.recorder_toggle = {
		type: 'simple',
		name: 'Record: start, pause or resume',
		keywords: ['record', 'recorder'],
		style: style(`REC\\n${v('recorder_elapsed')}`),
		steps: [{ down: [{ actionId: 'recorder_toggle', options: {} }], up: [] }],
		feedbacks: [
			{ feedbackId: 'recorder_recording', options: {}, style: { bgcolor: RED, color: WHITE } },
			{ feedbackId: 'recorder_paused', options: {}, style: { bgcolor: BLUE, color: WHITE } },
		],
	}
	recorder.push('recorder_toggle')
	for (const [id, text] of [
		['recorder_start', 'Start'],
		['recorder_pause', 'Pause'],
		['recorder_resume', 'Resume'],
		['recorder_stop', 'Stop'],
		['recorder_marker', 'Marker'],
	] as const) {
		recorder.push(id)
		presets[id] = {
			type: 'simple',
			name: `Recorder: ${text.toLowerCase()}`,
			keywords: ['record', 'recorder'],
			style: style(`${text}\\n${v('recorder_elapsed')}`),
			steps: [{ down: [{ actionId: id, options: {} }], up: [] }],
			feedbacks:
				id === 'recorder_start'
					? [{ feedbackId: 'recorder_recording', options: {}, style: { bgcolor: RED, color: WHITE } }]
					: id === 'recorder_pause'
						? [{ feedbackId: 'recorder_paused', options: {}, style: { bgcolor: BLUE, color: WHITE } }]
						: [],
		}
	}
	for (const [id, actionId, text] of [
		['player_pause', 'recording_pause', 'Player\\npause'],
		['player_resume', 'recording_resume', 'Player\\nresume'],
		['player_stop', 'recording_stop', 'Player\\nstop'],
	] as const) {
		player.push(id)
		presets[id] = {
			type: 'simple',
			name: `Recording player: ${text.split('\\n')[1]}`,
			keywords: ['player', 'recording'],
			style: style(text),
			steps: [{ down: [{ actionId, options: {} }], up: [] }],
			feedbacks: [],
		}
	}
	presets.connection_status = {
		type: 'simple',
		name: 'Connection status',
		keywords: ['status', 'connection'],
		style: style(`${v('console_name')}\\n${v('connection_state')}`, DARK, WHITE, '14'),
		steps: [{ down: [], up: [] }],
		feedbacks: [{ feedbackId: 'connected', options: {}, style: { bgcolor: combineRgb(0, 140, 60), color: WHITE } }],
	}

	const group = (id: string, name: string, list: string[]) => ({ id, type: 'simple' as const, name, presets: list })
	const structure: Section[] = [
		{
			id: 'channels',
			name: 'Channels',
			definitions: [
				group('channel_mute', 'Mute', channelMute),
				group('channel_listen', 'Listen', channelListen),
				group('faders', 'Virtual faders', faders),
				group('meters', 'Level meters', meters),
			],
		},
		{
			id: 'pads',
			name: 'Pads',
			definitions: [
				group('pads_press', 'Pads of the bank shown', pads),
				group('pads_hold', 'Pads played while held', holds),
			],
		},
		{
			id: 'recorder',
			name: 'Recorder',
			definitions: [group('recorder', 'Recorder', recorder), group('player', 'Recording player', player)],
		},
		{ id: 'banks', name: 'Banks', definitions: [group('banks', 'Pad banks', banks)] },
		{ id: 'status', name: 'Status', definitions: [group('status', 'Status', ['connection_status'])] },
	]
	return { structure, presets }
}
