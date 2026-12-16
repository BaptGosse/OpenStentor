import { BANKS, PADS_CHANNEL, channels as newChannels, nextColour, signal, steady, type Channel, type Recorder } from '#lib/desk.ts';
import { playClick, playKey, playSound } from '#lib/sounds.ts';

/** Sound of the drawn console: silent until something is pressed, then one bus for each fader. */
class Mixer {
	on = $state(false);
	#refused = false;
	#context: AudioContext | null = null;
	#buses: { gain: GainNode; analyser: AnalyserNode }[] = [];
	#master: AudioNode | null = null;
	#samples = new Float32Array(1024);
	#voices = new Map<string, GainNode>();

	toggle() {
		this.#refused = this.on;
		if (this.on) {
			this.on = false;
			void this.#context?.suspend();
		} else this.#start();
	}

	/** Called by every press: the first one turns the sound on, unless it was turned off on purpose. */
	wake(): boolean {
		if (!this.on && !this.#refused) this.#start();
		return this.on;
	}

	#start() {
		this.on = true;
		if (!this.#context) {
			const context = new AudioContext({ latencyHint: 'interactive' });
			const limiter = new DynamicsCompressorNode(context, { threshold: -14, ratio: 8, attack: 0.003, release: 0.12 });
			const volume = new GainNode(context, { gain: 0.6 });
			limiter.connect(volume).connect(context.destination);
			this.#context = context;
			this.#master = limiter;
			this.#buses = Array.from({ length: 6 }, () => {
				const gain = new GainNode(context, { gain: 0 });
				const analyser = new AnalyserNode(context, { fftSize: 1024 });
				gain.connect(analyser).connect(limiter);
				return { gain, analyser };
			});
		}
		void this.#context.resume();
	}

	/** Gives each bus the gain of its fader, its mute key and the listen keys. */
	follow(channels: Channel[]) {
		const context = this.#context;
		if (!context || !this.on) return;
		const solo = channels.some((c) => c.listening);
		this.#buses.forEach(({ gain }, i) => {
			const channel = channels[i];
			const open = channel && !channel.muted && (!solo || channel.listening);
			gain.gain.setTargetAtTime(open ? (channel.fader / 70) ** 2 : 0, context.currentTime, 0.015);
		});
	}

	level(index: number): number {
		const bus = this.#buses[index];
		if (!bus) return 0;
		bus.analyser.getFloatTimeDomainData(this.#samples);
		const peak = this.#samples.reduce((max, v) => Math.max(max, Math.abs(v)), 0);
		return peak < 0.001 ? 0 : Math.min(1, Math.max(0, 1 + (20 * Math.log10(peak)) / 60));
	}

	pad(name: string, seconds: number) {
		const bus = this.#buses[PADS_CHANNEL];
		if (!this.#context || !bus || !this.on) return;
		const voice = new GainNode(this.#context, { gain: 0.8 });
		voice.connect(bus.gain);
		this.#voices.set(name, voice);
		playSound(this.#context, name, voice, seconds);
	}

	stop(name: string) {
		const voice = this.#voices.get(name);
		this.#voices.delete(name);
		if (!voice || !this.#context) return;
		voice.gain.setTargetAtTime(0, this.#context.currentTime, 0.02);
		setTimeout(() => voice.disconnect(), 200);
	}

	key(index: number) {
		const bus = this.#buses[index];
		if (this.#context && bus && this.on) playKey(this.#context, index, bus.gain);
	}

	click() {
		if (this.wake() && this.#context && this.#master) playClick(this.#context, this.#master);
	}
}

export class DeskState {
	channels = $state(newChannels());
	recorder = $state<Recorder>('ready');
	recorded = $state(0);
	bank = $state(0);
	/** Seconds left for each pad that plays, by name. */
	playing = $state<Record<string, number>>({});
	/** Whether the meters of the voices move while there is no sound. */
	moving = $state(true);
	readonly sound = new Mixer();

	readonly pads = $derived(BANKS[this.bank] ?? []);
	readonly sounding = $derived(Object.keys(this.playing).length > 0);
	readonly solo = $derived(this.channels.some((c) => c.listening));

	tick(elapsed: number, now: number, still: boolean) {
		if (this.recorder === 'recording') this.recorded += elapsed;
		for (const [name, left] of Object.entries(this.playing)) {
			if (left <= elapsed) delete this.playing[name];
			else this.playing[name] = left - elapsed;
		}
		const live = this.moving && !still;
		this.sound.follow(this.channels);
		this.channels.forEach((channel, index) => {
			const silent = channel.muted || (index === PADS_CHANNEL && !this.sounding);
			let target = 0;
			if (this.sound.on && index <= PADS_CHANNEL) target = this.sound.level(index);
			else if (!silent) target = live ? signal(index, channel.fader, now) : steady(channel.fader);
			channel.level = live || this.sound.on ? Math.max(target, channel.level - elapsed * 1.6) : target;
		});
	}

	play(name: string, seconds: number) {
		if (name in this.playing) {
			delete this.playing[name];
			this.sound.stop(name);
			return;
		}
		this.sound.wake();
		this.sound.follow(this.channels);
		this.playing[name] = seconds;
		this.sound.pad(name, seconds);
	}

	pressKey(index: number) {
		const channel = this.channels[index];
		if (!channel) return;
		channel.colour = nextColour(channel.colour);
		this.sound.wake();
		this.sound.follow(this.channels);
		this.sound.key(index);
	}

	toggle(index: number, key: 'listening' | 'muted') {
		const channel = this.channels[index];
		if (channel) channel[key] = !channel[key];
		this.sound.click();
	}

	record() {
		this.recorder = this.recorder === 'recording' ? 'paused' : 'recording';
		this.sound.click();
	}

	turnBank(by: number) {
		this.bank = (this.bank + by + BANKS.length) % BANKS.length;
		this.sound.click();
	}
}
