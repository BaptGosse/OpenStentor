import { InstanceBase, InstanceStatus, type SomeCompanionConfigField } from '@companion-module/base'
import { buildActions, type ActionsSchema } from './actions.js'
import { GetConfigFields, normaliseConfig, type ModuleConfig, type ModuleSecrets } from './config.js'
import type { Env } from './env.js'
import { buildFeedbacks, type FeedbacksSchema } from './feedbacks.js'
import { buildPresets } from './presets.js'
import { Session, type SessionChange } from './session.js'
import { UpgradeScripts } from './upgrades.js'
import { variableDefinitions, type VariablesSchema } from './variables.js'

export type ModuleSchema = {
	config: ModuleConfig
	secrets: ModuleSecrets
	actions: ActionsSchema
	feedbacks: FeedbacksSchema
	variables: VariablesSchema
}

export { UpgradeScripts }

const FEEDBACK_DELAY_MS = 50

export default class ModuleInstance extends InstanceBase<ModuleSchema> {
	private session: Session | null = null
	private choicesSignature = ''
	private presetSignature = ''
	private feedbackTimer: ReturnType<typeof setTimeout> | null = null
	private pendingMeters = false
	private pendingAll = false

	async init(config: ModuleConfig, _isFirstInit: boolean, secrets: ModuleSecrets | undefined): Promise<void> {
		this.variablesAndPresets()
		this.start(config, secrets)
	}

	async configUpdated(config: ModuleConfig, secrets: ModuleSecrets | undefined): Promise<void> {
		this.stopSession()
		this.variablesAndPresets()
		this.start(config, secrets)
	}

	async destroy(): Promise<void> {
		this.stopSession()
	}

	getConfigFields(): SomeCompanionConfigField[] {
		return GetConfigFields()
	}

	private env(): Env | null {
		return this.session ? { session: this.session, label: this.label } : null
	}

	private variablesAndPresets(): void {
		this.setVariableDefinitions(variableDefinitions())
	}

	private start(config: ModuleConfig, secrets: ModuleSecrets | undefined): void {
		const settings = normaliseConfig(config)
		const token = secrets?.token?.trim() ?? ''
		if (token === '') {
			this.updateStatus(InstanceStatus.BadConfig, 'Enter the token of the OpenStentor WebSocket')
			return
		}
		const session = new Session({
			host: settings.host,
			port: settings.port,
			token,
			console: settings.console > 0 ? settings.console : null,
			metersHz: settings.meters_hz,
		})
		this.session = session
		session.on('log', (level, message) => this.log(level, message))
		session.on('changed', (changes) => this.onChanged(changes))
		this.choicesSignature = ''
		this.presetSignature = ''
		this.publishDefinitions(true)
		this.updateStatus(InstanceStatus.Connecting)
		this.pushVariables()
		session.start()
	}

	private stopSession(): void {
		if (this.feedbackTimer) clearTimeout(this.feedbackTimer)
		this.feedbackTimer = null
		this.session?.stop()
		this.session = null
	}

	private publishDefinitions(force = false): void {
		const env = this.env()
		if (!env) return
		const model = env.session.model
		const applicationSignature = `${model.obsSignature()}|${model.mixSignature()}|${model.destinationSignature()}|${model.compositionSignature()}`
		const choices = `${model.channelSignature()}|${model.recordings.map((r) => `${r.uid}:${r.name}`).join(',')}|${env.label}|${applicationSignature}`
		if (force || choices !== this.choicesSignature) {
			this.choicesSignature = choices
			this.setActionDefinitions(buildActions(env))
			this.setFeedbackDefinitions(buildFeedbacks(env))
		}
		const presets = `${model.padLayoutSignature()}|${env.label}|${applicationSignature}`
		if (force || presets !== this.presetSignature) {
			this.presetSignature = presets
			const built = buildPresets(env)
			this.setPresetDefinitions(built.structure, built.presets)
		}
	}

	private pushVariables(): void {
		if (this.session) this.setVariableValues(this.session.model.variables())
	}

	private onChanged(changes: Set<SessionChange>): void {
		if (!this.session) return
		if (changes.size === 1 && changes.has('meters')) {
			this.pendingMeters = true
			this.scheduleFeedbacks()
			return
		}
		if (changes.has('link') || changes.has('connection') || changes.has('refreshed')) this.updateModuleStatus()
		this.publishDefinitions()
		this.pushVariables()
		this.pendingAll = true
		this.scheduleFeedbacks()
	}

	private updateModuleStatus(): void {
		const session = this.session
		if (!session) return
		const model = session.model
		switch (model.link) {
			case 'connecting':
				this.updateStatus(InstanceStatus.Connecting)
				break
			case 'bad_token':
				this.updateStatus(
					InstanceStatus.AuthenticationFailure,
					'The token was refused: check it in the connection settings',
				)
				break
			case 'unreachable':
				this.updateStatus(
					InstanceStatus.ConnectionFailure,
					session.linkDetail
						? `Cannot reach OpenStentor (${session.linkDetail})`
						: 'Cannot reach OpenStentor: is its WebSocket on?',
				)
				break
			case 'ok':
				if (model.consoleConnected || model.connectionState === '') this.updateStatus(InstanceStatus.Ok)
				else this.updateStatus(InstanceStatus.UnknownWarning, `Console: ${model.connectionState}`)
				break
		}
	}

	private scheduleFeedbacks(): void {
		if (this.feedbackTimer) return
		this.feedbackTimer = setTimeout(() => {
			this.feedbackTimer = null
			const all = this.pendingAll
			const meters = this.pendingMeters
			this.pendingAll = false
			this.pendingMeters = false
			if (all) this.checkAllFeedbacks()
			else if (meters) this.checkFeedbacks('channel_bar')
		}, FEEDBACK_DELAY_MS)
	}
}
