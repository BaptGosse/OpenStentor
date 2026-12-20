import type { SomeCompanionConfigField } from '@companion-module/base'
import { DEFAULT_HOST, DEFAULT_PORT } from './protocol.js'

export type ModuleConfig = {
	host: string
	port: number
	console: number
	meters_hz: number
}

export type ModuleSecrets = {
	token: string
}

export const DEFAULT_CONFIG: ModuleConfig = { host: DEFAULT_HOST, port: DEFAULT_PORT, console: 0, meters_hz: 5 }

export function GetConfigFields(): SomeCompanionConfigField[] {
	return [
		{
			type: 'static-text',
			id: 'info',
			label: 'OpenStentor',
			width: 12,
			value:
				'Turn on the WebSocket in the OpenStentor preferences (Settings, Remote control). The token is in ' +
				'~/.config/openstentor/api-token on Linux, or in the same folder of your user profile on other systems.',
		},
		{ type: 'textinput', id: 'host', label: 'Host', width: 8, default: DEFAULT_HOST },
		{ type: 'number', id: 'port', label: 'Port', width: 4, min: 1, max: 65535, default: DEFAULT_PORT },
		{ type: 'secret-text', id: 'token', label: 'Token', width: 12 },
		{
			type: 'number',
			id: 'console',
			label: 'Console number (0 follows the console shown in the application)',
			width: 6,
			min: 0,
			max: 16,
			default: 0,
			asInteger: true,
		},
		{
			type: 'number',
			id: 'meters_hz',
			label: 'Level meter updates per second (0 turns the meters off)',
			width: 6,
			min: 0,
			max: 30,
			default: 5,
			asInteger: true,
		},
	]
}

export function normaliseConfig(config: Partial<ModuleConfig> | null | undefined): ModuleConfig {
	const port = Number(config?.port)
	const console = Number(config?.console)
	const meters = Number(config?.meters_hz)
	return {
		host: (config?.host ?? '').trim() || DEFAULT_HOST,
		port: Number.isInteger(port) && port > 0 && port < 65536 ? port : DEFAULT_PORT,
		console: Number.isInteger(console) && console > 0 ? console : 0,
		meters_hz: Number.isFinite(meters) && meters >= 0 ? Math.min(30, Math.round(meters)) : DEFAULT_CONFIG.meters_hz,
	}
}
