import {
	combineRgb,
	type CompanionButtonStyleProps,
	type CompanionPresetDefinitions,
	type CompanionPresetSection,
} from '@companion-module/base'
import type { Env } from './env.js'
import type { ModuleSchema } from './main.js'
import { padColour } from './protocol.js'
import { BANK_COUNT, CHANNEL_COUNT, LAN_OUTPUTS, PAD_COUNT } from './state.js'

type Presets = CompanionPresetDefinitions<ModuleSchema>
type Section = CompanionPresetSection<ModuleSchema>

const WHITE = combineRgb(255, 255, 255)
const BLACK = combineRgb(0, 0, 0)
const DARK = combineRgb(24, 24, 30)
const RED = combineRgb(200, 30, 30)
const BLUE = combineRgb(0, 71, 255)
const VIOLET = combineRgb(112, 0, 255)
const GREEN = combineRgb(0, 140, 60)
const ORANGE = combineRgb(255, 122, 0)

const MOST_SCENES = 32
const MOST_COMPOSITIONS = 32
const MOST_DESTINATIONS = 8
const MOST_MIXES = 4
const MOST_STRIPS = 12

/** Text of a key that comes from the application: Companion would read `$(…)` in it as a variable. */
function plain(text: string): string {
	return text.replaceAll('$(', '$ (')
}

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

	const obs: string[] = []
	const scenes: string[] = []
	model.obs.scenes.slice(0, MOST_SCENES).forEach((scene, i) => {
		const id = `obs_scene_${i + 1}`
		scenes.push(id)
		presets[id] = {
			type: 'simple',
			name: `OBS scene: ${plain(scene)}`,
			keywords: ['obs', 'scene', 'tally'],
			style: style(plain(scene), DARK, WHITE, '14'),
			steps: [{ down: [{ actionId: 'obs_scene', options: { scene } }], up: [] }],
			feedbacks: [
				{ feedbackId: 'obs_preview', options: { scene }, style: { bgcolor: GREEN, color: WHITE } },
				{ feedbackId: 'obs_program', options: { scene }, style: { bgcolor: RED, color: WHITE } },
			],
		}
	})
	const compositions: string[] = []
	model.compositions.slice(0, MOST_COMPOSITIONS).forEach((composition, i) => {
		const id = `composition_${i + 1}`
		compositions.push(id)
		presets[id] = {
			type: 'simple',
			name: `Composition: ${plain(composition.name)}`,
			keywords: ['composition', 'scene', 'macro'],
			style: style(plain(composition.name), DARK, WHITE, '14'),
			steps: [{ down: [{ actionId: 'composition_run', options: { composition: composition.name } }], up: [] }],
			feedbacks: [],
		}
	})
	if (compositions.length > 0) {
		presets.composition_stop = {
			type: 'simple',
			name: 'Composition: stop the one that runs',
			keywords: ['composition', 'stop'],
			style: style('Stop\\ncomposition', DARK, WHITE, '14'),
			steps: [{ down: [{ actionId: 'composition_stop', options: {} }], up: [] }],
			feedbacks: [],
		}
		compositions.push('composition_stop')
	}
	presets.obs_take = {
		type: 'simple',
		name: 'OBS: take the preview on air',
		keywords: ['obs', 'take', 'transition'],
		style: style(`Take\\n${v('obs_preview')}`, DARK, WHITE, '14'),
		steps: [{ down: [{ actionId: 'obs_take', options: {} }], up: [] }],
		feedbacks: [{ feedbackId: 'obs_studio', options: {}, style: { bgcolor: VIOLET, color: WHITE } }],
	}
	presets.obs_studio = {
		type: 'simple',
		name: 'OBS: studio mode',
		keywords: ['obs', 'studio'],
		style: style(`Studio\\n${v('obs_studio')}`),
		steps: [{ down: [{ actionId: 'obs_studio', options: { mode: 'toggle' } }], up: [] }],
		feedbacks: [{ feedbackId: 'obs_studio', options: {}, style: { bgcolor: VIOLET, color: WHITE } }],
	}
	presets.obs_status = {
		type: 'simple',
		name: 'OBS: connection and scene on air',
		keywords: ['obs', 'status'],
		style: style(`OBS ${v('obs_state')}\\n${v('obs_program')}`, DARK, WHITE, '14'),
		steps: [{ down: [], up: [] }],
		feedbacks: [{ feedbackId: 'obs_connected', options: {}, style: { bgcolor: GREEN, color: WHITE } }],
	}
	obs.push('obs_take', 'obs_studio', 'obs_status')

	const onair: string[] = []
	const starting = () => ({
		feedbackId: 'onair_starting' as const,
		options: {} as Record<string, never>,
		style: { bgcolor: ORANGE, color: BLACK },
	})
	const trouble = (destination: number) => ({
		feedbackId: 'onair_trouble' as const,
		options: { destination },
		style: { bgcolor: ORANGE, color: BLACK },
	})
	const live = (destination: number) => ({
		feedbackId: 'onair_live' as const,
		options: { destination },
		style: { bgcolor: RED, color: WHITE },
	})
	const onairFeedbacks = (destination: number) => [starting(), trouble(destination), live(destination)]
	presets.onair_toggle = {
		type: 'simple',
		name: 'On air: start or stop the radio stream',
		keywords: ['on air', 'stream', 'radio'],
		style: style(`ON AIR\\n${v('onair_state')}`, DARK, WHITE, '14'),
		steps: [{ down: [{ actionId: 'onair_toggle', options: { destination: 0 } }], up: [] }],
		feedbacks: onairFeedbacks(0),
	}
	presets.onair_start = {
		type: 'simple',
		name: 'On air: start',
		keywords: ['on air', 'stream', 'radio'],
		style: style('Go on\\nair'),
		steps: [{ down: [{ actionId: 'onair_start', options: { destination: 0 } }], up: [] }],
		feedbacks: onairFeedbacks(0),
	}
	presets.onair_stop = {
		type: 'simple',
		name: 'On air: stop',
		keywords: ['on air', 'stream', 'radio'],
		style: style('Off\\nair'),
		steps: [{ down: [{ actionId: 'onair_stop', options: { destination: 0 } }], up: [] }],
		feedbacks: [],
	}
	onair.push('onair_toggle', 'onair_start', 'onair_stop')
	const destinations: string[] = []
	for (const destination of model.streaming.destinations.slice(0, MOST_DESTINATIONS)) {
		const id = `onair_destination_${destination.index}`
		destinations.push(id)
		presets[id] = {
			type: 'simple',
			name: `On air: destination ${destination.index}`,
			keywords: ['on air', 'destination'],
			style: style(`${plain(destination.name)}\\nstop`, DARK, WHITE, '14'),
			steps: [{ down: [{ actionId: 'onair_stop', options: { destination: destination.index } }], up: [] }],
			feedbacks: [trouble(destination.index), live(destination.index)],
		}
	}

	const network: string[] = []
	presets.share_toggle = {
		type: 'simple',
		name: 'Share the sound on the network',
		keywords: ['share', 'network', 'stream', 'lan'],
		style: style(`Share\\n${v('share_state')}`, DARK, WHITE, '14'),
		steps: [{ down: [{ actionId: 'share_set', options: { mode: 'toggle' } }], up: [] }],
		feedbacks: [{ feedbackId: 'share_on', options: { output: 'http' }, style: { bgcolor: VIOLET, color: WHITE } }],
	}
	network.push('share_toggle')
	for (const output of LAN_OUTPUTS.filter((o) => o.id !== 'http')) {
		const id = `lan_${output.id.replace('-', '_')}`
		network.push(id)
		presets[id] = {
			type: 'simple',
			name: `Network output: ${output.label}`,
			keywords: ['network', 'lan', output.id],
			style: style(output.label, DARK, WHITE, '14'),
			steps: [{ down: [{ actionId: 'lan_output', options: { output: output.id, mode: 'toggle' } }], up: [] }],
			feedbacks: [{ feedbackId: 'share_on', options: { output: output.id }, style: { bgcolor: VIOLET, color: WHITE } }],
		}
	}

	const mixGroups: { id: string; name: string; presets: string[] }[] = []
	for (const mix of model.mixes.slice(0, MOST_MIXES)) {
		const list: string[] = []
		for (const strip of mix.channels.slice(0, MOST_STRIPS)) {
			const id = `mix_${mix.id}_mute_${strip.channel}`
			list.push(id)
			presets[id] = {
				type: 'simple',
				name: `Mute ${plain(strip.name)} in ${plain(mix.name)}`,
				keywords: ['mix', 'mute', 'channel'],
				style: style(`${plain(strip.name)}\\n${plain(mix.name)}`, DARK, WHITE, '14'),
				steps: [
					{
						down: [{ actionId: 'mix_strip_mute', options: { mix: mix.id, channel: strip.channel, mode: 'toggle' } }],
						up: [],
					},
				],
				feedbacks: [
					{
						feedbackId: 'mix_strip_out',
						options: { mix: mix.id, channel: strip.channel },
						style: { bgcolor: combineRgb(60, 60, 70), color: combineRgb(150, 150, 160) },
					},
					{
						feedbackId: 'mix_strip_muted',
						options: { mix: mix.id, channel: strip.channel },
						style: { bgcolor: RED, color: WHITE },
					},
				],
			}
		}
		mixGroups.push({ id: `mix_${mix.id}`, name: plain(mix.name), presets: list })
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
		{
			id: 'obs',
			name: 'OBS',
			definitions: [
				...(scenes.length > 0 ? [group('obs_scenes', 'Scenes (red on air, green in preview)', scenes)] : []),
				group('obs_controls', 'Studio mode', obs),
			],
		},
		...(compositions.length > 0
			? [
					{
						id: 'compositions',
						name: 'Compositions',
						definitions: [group('compositions', 'Run a composition', compositions)],
					},
				]
			: []),
		{
			id: 'onair',
			name: 'On air',
			definitions: [
				group('onair', 'Radio stream', onair),
				...(destinations.length > 0 ? [group('onair_destinations', 'Stop one destination', destinations)] : []),
			],
		},
		{ id: 'network', name: 'Network', definitions: [group('network', 'Sharing the sound', network)] },
		...(mixGroups.length > 0
			? [{ id: 'mixes', name: 'Mixes', definitions: mixGroups.map((g) => group(g.id, g.name, g.presets)) }]
			: []),
		{ id: 'status', name: 'Status', definitions: [group('status', 'Status', ['connection_status'])] },
	]
	return { structure, presets }
}
