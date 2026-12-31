import { describe, expect, it } from 'vitest'
import { ConsoleModel, formatClock } from '../src/state.js'
import { sampleLan, sampleMixes, sampleObs, sampleState, sampleStreaming } from './helpers.js'

function loaded(): ConsoleModel {
	const model = new ConsoleModel()
	model.setLink('ok')
	model.applyState(sampleState())
	return model
}

describe('formatClock', () => {
	it('writes mm:ss, and h:mm:ss from one hour', () => {
		expect(formatClock(0)).toBe('00:00')
		expect(formatClock(65_999)).toBe('01:05')
		expect(formatClock(3_725_000)).toBe('1:02:05')
		expect(formatClock(-5)).toBe('00:00')
	})
})

describe('ConsoleModel from state.get', () => {
	it('fills channels, the current bank and the recorder', () => {
		const model = loaded()
		expect(model.channel(1)?.title).toBe('Alice')
		expect(model.channel(2)?.muted).toBe(true)
		expect(model.bank).toBe(2)
		expect(model.pad(0, 2)).toMatchObject({ name: 'Horn', active: true, colour: 0, hold: true })
		expect(model.recorder.state).toBe('idle')
		expect(model.consoleConnected).toBe(true)
	})

	it('keeps the pads of other banks from pads.list without touching the current one', () => {
		const model = loaded()
		model.applyPadList([
			{ bank: 1, pad: 4, kind: 'sound', name: 'Jingle', active: false },
			{ bank: 2, pad: 1, kind: 'sound', name: 'stale', active: false },
		])
		expect(model.pad(1, 4)?.name).toBe('Jingle')
		expect(model.pad(2, 1)?.name).toBe('Applause')
	})

	it('forgets the pads of the previous bank when state.get is read again', () => {
		const model = loaded()
		const next = sampleState()
		next.pads = { bank: 3, slots: [{ pad: 5, name: 'Only', assigned: true, active: false, colour: 5, hold: false }] }
		model.applyState(next)
		expect(model.pad(0, 5)?.name).toBe('Only')
		expect(model.pad(3, 1)).toBeUndefined()
	})

	it('picks the console name from consoles.list: the shown one, or the configured number', () => {
		const model = loaded()
		const list = [
			{ number: 1, name: 'Studio', model: 'Pro II', state: 'connected', shown: false },
			{ number: 2, name: 'Duo', model: 'Duo', state: 'connected', shown: true },
		]
		model.applyConsoles(list, null)
		expect(model.consoleName).toBe('Duo')
		model.applyConsoles(list, 1)
		expect(model.consoleName).toBe('Studio')
	})
})

describe('ConsoleModel from events', () => {
	it('updates a channel with the whole channel of the event', () => {
		const model = loaded()
		const changed = model.applyEvent({
			topic: 'channel',
			console: 'Studio',
			channel: 3,
			label: '3',
			name: 'Combo 3',
			virtual: false,
			muted: true,
			listening: true,
			level: 0.8,
		})
		expect(changed.has('channel')).toBe(true)
		expect(model.channel(3)).toMatchObject({ muted: true, listening: true, level: 0.8, name: 'Combo 3' })
		expect(model.channel(3)).not.toHaveProperty('topic')
		expect(model.channel(3)).not.toHaveProperty('console')
	})

	it('updates a pad and flags a layout change only for a new name', () => {
		const model = loaded()
		const started = model.applyEvent({ topic: 'pad', bank: 2, pad: 1, name: 'Applause', active: true })
		expect(model.pad(2, 1)?.active).toBe(true)
		expect(model.pad(2, 1)?.colour).toBe(3)
		expect(started.has('pad_layout')).toBe(false)
		const renamed = model.applyEvent({ topic: 'pad', bank: 2, pad: 1, name: 'Clap', active: true })
		expect(renamed.has('pad_layout')).toBe(true)
		expect(model.pad(0, 1)?.name).toBe('Clap')
	})

	it('follows the bank and flags a layout change', () => {
		const model = loaded()
		const changed = model.applyEvent({ topic: 'bank', bank: 5 })
		expect(model.bank).toBe(5)
		expect(changed.has('bank')).toBe(true)
		expect(changed.has('pad_layout')).toBe(true)
	})

	it('follows the recorder', () => {
		const model = loaded()
		model.applyEvent({ topic: 'recorder', state: 'recording', elapsed_ms: 62_000, remaining_s: 600 })
		expect(model.recorder.state).toBe('recording')
		expect(model.variables().recorder_elapsed).toBe('01:02')
		expect(model.variables().recorder_remaining).toBe('10:00')
	})

	it('follows the connection to the console', () => {
		const model = loaded()
		model.applyEvent({ topic: 'connection', state: 'searching', detail: '' })
		expect(model.consoleConnected).toBe(false)
		expect(model.variables().connection_state).toBe('searching')
	})

	it('reads meters, with silence for a missing level', () => {
		const model = loaded()
		model.applyEvent({
			topic: 'meters',
			channels: [
				{ peak_db: -12, rms_db: -20, clip: false },
				{ peak_db: null, rms_db: null, clip: true },
			],
			main: { peak_db: -3, rms_db: -9, clip: false },
		})
		expect(model.meters.get(1)).toEqual({ peakDb: -12, rmsDb: -20, clip: false })
		expect(model.meters.get(2)).toMatchObject({ peakDb: -120, clip: true })
		expect(model.mainMeter.peakDb).toBe(-3)
	})
})

describe('variables', () => {
	it('names channels by title, then name, then label, and reports mute and level', () => {
		const variables = loaded().variables()
		expect(variables.channel_1_name).toBe('Alice')
		expect(variables.channel_2_name).toBe('2')
		expect(variables.channel_2_muted).toBe('MUTED')
		expect(variables.channel_1_muted).toBe('ON')
		expect(variables.channel_7_label).toBe('V1')
		expect(variables.channel_1_level).toBe(50)
		expect(variables.pad_1_name).toBe('Applause')
		expect(variables.pad_3_name).toBe('')
		expect(variables.bank_current).toBe(2)
		expect(variables.console_model).toBe('RØDECaster Pro II')
		expect(variables.show_name).toBe('Morning')
		expect(variables.connection_state).toBe('connected')
	})

	it('shows the module status when the link is down, and forgets the console', () => {
		const model = loaded()
		model.clear()
		model.setLink('bad_token')
		expect(model.variables().connection_state).toBe('bad token')
		expect(model.variables().channel_1_name).toBe('')
		expect(model.consoleConnected).toBe(false)
	})
})

describe('OBS, going on air, sharing and mixes', () => {
	function withApplication(): ConsoleModel {
		const model = loaded()
		model.applyEvent({ topic: 'obs', ...sampleObs() })
		model.applyEvent({ topic: 'streaming', ...sampleStreaming() })
		model.applyEvent({ topic: 'lan', ...sampleLan() })
		model.applyEvent({ topic: 'mixes', ...sampleMixes() })
		return model
	}

	it('keeps what each event says and flags the group that changed', () => {
		const model = loaded()
		expect(model.obs.state).toBe('off')
		expect(model.applyEvent({ topic: 'obs', ...sampleObs() }).has('obs')).toBe(true)
		expect(model.applyEvent({ topic: 'streaming', ...sampleStreaming() }).has('streaming')).toBe(true)
		expect(model.applyEvent({ topic: 'lan', ...sampleLan() }).has('lan')).toBe(true)
		expect(model.applyEvent({ topic: 'mixes', ...sampleMixes() }).has('mixes')).toBe(true)
		expect(model.obs.scenes).toEqual(['Intro', 'Interview', 'Outro'])
		expect(model.obs).not.toHaveProperty('topic')
		expect(model.liveDestinations()).toBe(1)
		expect(model.output('http')?.running).toBe(true)
	})

	it('reads a muted or left-out channel of a mix by its position', () => {
		const model = withApplication()
		expect(model.stripMuted(3, 2)).toBe(true)
		expect(model.stripMuted(3, 3)).toBe(false)
		expect(model.stripMuted(9, 2)).toBe(false)
		expect(model.stripIn(3, 1)).toBe(false)
		expect(model.stripIn(3, 2)).toBe(true)
	})

	it('has variables for them, and forgets them with the link', () => {
		const model = withApplication()
		expect(model.variables()).toMatchObject({
			obs_state: 'connected',
			obs_program: 'Intro',
			obs_preview: 'Interview',
			obs_studio: 'STUDIO',
			onair_state: 'On air',
			onair_code: 'on',
			onair_live: 1,
			share_state: 'ON',
			share_address: 'http://192.168.1.20:9174/listen',
			mix_1_name: 'Radio',
			mix_2_name: '',
		})
		model.clear()
		expect(model.variables()).toMatchObject({ obs_state: 'off', onair_code: 'off', share_state: 'OFF', mix_1_name: '' })
	})

	it('has signatures that move with the scenes, the mixes and the destinations', () => {
		const model = withApplication()
		const before = [model.obsSignature(), model.mixSignature(), model.destinationSignature()]
		model.applyEvent({ topic: 'obs', ...sampleObs(), scenes: ['Intro'] })
		expect(model.obsSignature()).not.toBe(before[0])
		model.applyEvent({ topic: 'mixes', mixes: [] })
		expect(model.mixSignature()).not.toBe(before[1])
		model.applyEvent({ topic: 'streaming', ...sampleStreaming(), destinations: [] })
		expect(model.destinationSignature()).not.toBe(before[2])
	})
})
