import type { CompanionVariableDefinitions } from '@companion-module/base'
import { CHANNEL_COUNT, PAD_COUNT } from './state.js'

export type VariablesSchema = Record<string, string | number | boolean>

export function variableDefinitions(): CompanionVariableDefinitions<VariablesSchema> {
	const definitions: CompanionVariableDefinitions<VariablesSchema> = {
		console_name: { name: 'Console name' },
		console_model: { name: 'Console model' },
		firmware: { name: 'Console firmware' },
		show_name: { name: 'Current show' },
		connection_state: { name: 'Connection state (connected, demo, searching, connecting, bad token, unreachable...)' },
		recorder_state: { name: 'Recorder state (idle, recording, paused)' },
		recorder_elapsed: { name: 'Recorder elapsed time (mm:ss, h:mm:ss from one hour)' },
		recorder_remaining: { name: 'Recording time left on the card (mm:ss)' },
		bank_current: { name: 'Pad bank shown on the console (1 to 8)' },
	}
	for (let n = 1; n <= CHANNEL_COUNT; n++) {
		definitions[`channel_${n}_name`] = { name: `Channel ${n} name` }
		definitions[`channel_${n}_label`] = { name: `Channel ${n} label (fader name on the console)` }
		definitions[`channel_${n}_muted`] = { name: `Channel ${n} mute state (MUTED or ON)` }
		definitions[`channel_${n}_listening`] = { name: `Channel ${n} listen state (LISTEN or empty)` }
		definitions[`channel_${n}_level`] = { name: `Channel ${n} level (percent)` }
	}
	for (let pad = 1; pad <= PAD_COUNT; pad++) {
		definitions[`pad_${pad}_name`] = { name: `Pad ${pad} name in the current bank` }
	}
	return definitions
}
