import { combineRgb, type CompanionFeedbackDefinitions, type DropdownChoice } from '@companion-module/base'
import { bankChoices, channelChoices, padChoices } from './actions.js'
import type { Env } from './env.js'
import { drawBar, dbToFraction } from './meter.js'
import { padColour } from './protocol.js'

export type FeedbacksSchema = {
	connected: { type: 'boolean'; options: Record<string, never> }
	channel_muted: { type: 'boolean'; options: { channel: number } }
	channel_listening: { type: 'boolean'; options: { channel: number } }
	pad_active: { type: 'boolean'; options: { bank: number; pad: number } }
	bank_current: { type: 'boolean'; options: { bank: number } }
	recorder_recording: { type: 'boolean'; options: Record<string, never> }
	recorder_paused: { type: 'boolean'; options: Record<string, never> }
	pad_colour: { type: 'advanced'; options: { bank: number; pad: number } }
	channel_bar: { type: 'advanced'; options: { channel: number; source: 'peak' | 'rms' | 'fader' } }
}

const WHITE = combineRgb(255, 255, 255)
const BLACK = combineRgb(0, 0, 0)

function channelOption(env: Env, only?: 'physical' | 'virtual') {
	const choices = channelChoices(env.session.model, only)
	return { id: 'channel' as const, type: 'dropdown' as const, label: 'Channel', choices, default: choices[0]?.id ?? 1 }
}

export function buildFeedbacks(env: Env): CompanionFeedbackDefinitions<FeedbacksSchema> {
	const model = env.session.model
	const meterChoices: DropdownChoice[] = [{ id: 0, label: 'Main mix (meters only)' }, ...channelChoices(model)]
	return {
		connected: {
			type: 'boolean',
			name: 'Connected to the application and the console',
			defaultStyle: { bgcolor: combineRgb(0, 140, 60), color: WHITE },
			options: [],
			callback: () => model.consoleConnected,
		},
		channel_muted: {
			type: 'boolean',
			name: 'Channel is muted',
			defaultStyle: { bgcolor: combineRgb(200, 30, 30), color: WHITE },
			options: [channelOption(env)],
			callback: ({ options }) => model.channel(options.channel)?.muted === true,
		},
		channel_listening: {
			type: 'boolean',
			name: 'Channel is in listen mode',
			defaultStyle: { bgcolor: combineRgb(0, 71, 255), color: WHITE },
			options: [channelOption(env, 'physical')],
			callback: ({ options }) => model.channel(options.channel)?.listening === true,
		},
		pad_active: {
			type: 'boolean',
			name: 'Pad is playing',
			defaultStyle: { bgcolor: WHITE, color: BLACK },
			options: [
				{ id: 'bank', type: 'dropdown', label: 'Bank', choices: bankChoices(true), default: 0 },
				{ id: 'pad', type: 'dropdown', label: 'Pad', choices: padChoices(), default: 1 },
			],
			callback: ({ options }) => model.pad(options.bank, options.pad)?.active === true,
		},
		bank_current: {
			type: 'boolean',
			name: 'Pad bank is the one shown',
			defaultStyle: { bgcolor: combineRgb(112, 0, 255), color: WHITE },
			options: [{ id: 'bank', type: 'dropdown', label: 'Bank', choices: bankChoices(false), default: 1 }],
			callback: ({ options }) => model.bank === options.bank,
		},
		recorder_recording: {
			type: 'boolean',
			name: 'Recorder is recording',
			defaultStyle: { bgcolor: combineRgb(221, 25, 25), color: WHITE },
			options: [],
			callback: () => model.recorder.state === 'recording',
		},
		recorder_paused: {
			type: 'boolean',
			name: 'Recorder is paused',
			defaultStyle: { bgcolor: combineRgb(0, 71, 255), color: WHITE },
			options: [],
			callback: () => model.recorder.state === 'paused',
		},
		pad_colour: {
			type: 'advanced',
			name: 'Pad colour of the console as the key background',
			affectedProperties: ['bgcolor', 'color'],
			options: [
				{ id: 'bank', type: 'dropdown', label: 'Bank', choices: bankChoices(true), default: 0 },
				{ id: 'pad', type: 'dropdown', label: 'Pad', choices: padChoices(), default: 1 },
			],
			callback: ({ options }) => {
				const entry = model.pad(options.bank, options.pad)
				if (!entry || !entry.assigned) return {}
				return { bgcolor: padColour(entry.colour), color: BLACK }
			},
		},
		channel_bar: {
			type: 'advanced',
			name: 'Level bar of a channel (meter or fader)',
			affectedProperties: ['imageBuffer'],
			options: [
				{ id: 'channel', type: 'dropdown', label: 'Channel', choices: meterChoices, default: 1 },
				{
					id: 'source',
					type: 'dropdown',
					label: 'Shows',
					choices: [
						{ id: 'peak', label: 'Peak meter' },
						{ id: 'rms', label: 'RMS meter' },
						{ id: 'fader', label: 'Fader level' },
					],
					default: 'peak',
				},
			],
			callback: ({ options, image }) => {
				let fraction = 0
				let clip = false
				if (options.source === 'fader') {
					fraction = model.channel(options.channel)?.level ?? 0
				} else {
					const reading = options.channel === 0 ? model.mainMeter : model.meters.get(options.channel)
					if (reading) {
						fraction = dbToFraction(options.source === 'rms' ? reading.rmsDb : reading.peakDb)
						clip = reading.clip
					}
				}
				const bar = drawBar(fraction, clip, image?.width ?? 72, image?.height ?? 72)
				return {
					imageBuffer: bar.data,
					imageBufferEncoding: { pixelFormat: 'RGBA' },
					imageBufferPosition: { x: bar.x, y: bar.y, width: bar.width, height: bar.height },
				}
			},
		},
	}
}
