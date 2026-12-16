<script lang="ts">
	import type { Attachment } from 'svelte/attachments';
	import { prefersReducedMotion } from 'svelte/motion';
	import {
		BANKS,
		BODY,
		FACE,
		channels as newChannels,
		clock,
		nextColour,
		OUTLINES,
		PADS_CHANNEL,
		signal,
		steady,
		type Part,
		type Recorder
	} from '#lib/desk.ts';

	let { lit = null }: { lit?: Part | null } = $props();

	const id = $props.id();
	const channels = $state(newChannels());
	const desk = $derived(channels.slice(0, 6));
	let moving = $state(true);
	let recorder = $state<Recorder>('ready');
	let recorded = $state(0);
	let bank = $state(0);
	/** Seconds left for each pad that plays, by name. */
	let playing = $state<Record<string, number>>({});

	const pads = $derived(BANKS[bank] ?? []);
	const live = $derived(moving && !prefersReducedMotion.current);
	const sounding = $derived(Object.keys(playing).length > 0);
	const lamp = $derived({ ready: '#8a1c16', recording: '#f7281e', paused: '#ff9012' }[recorder]);

	/** Geometry in the proportions of the console, see DESIGN.md. */
	const VIEW = { x: 72, y: 0, w: 1658, h: 1456 };
	const centre = (index: number) => 297 + 164 * index;
	const capY = (fader: number) => 1247 - 5.36 * fader;
	const padX = (index: number) => (index < 4 ? 1280 : 1467);
	const padY = (index: number) => 554 + 191 * (index % 4);
	const area = (x: number, y: number, w: number, h: number) =>
		`left:${((x - VIEW.x) / VIEW.w) * 100}%;top:${((y - VIEW.y) / VIEW.h) * 100}%;width:${(w / VIEW.w) * 100}%;height:${(h / VIEW.h) * 100}%`;

	const MARKS = Array.from({ length: 11 }, (_, i) => 711 + 53.6 * i);
	const KNOBS = [
		{ x: 1184, colour: '#ff5cf0', angle: -80 },
		{ x: 1321, colour: '#4bef5c', angle: 28 },
		{ x: 1459, colour: '#49b4ff', angle: -125 },
		{ x: 1597, colour: '#ffa24a', angle: 128 }
	];

	const run: Attachment<HTMLElement> = (node) => {
		let frame = 0;
		let last = 0;
		const draw = (now: number) => {
			frame = requestAnimationFrame(draw);
			const elapsed = Math.min(0.1, (now - last) / 1000);
			if (elapsed < 0.03) return;
			last = now;
			if (recorder === 'recording') recorded += elapsed;
			for (const [name, left] of Object.entries(playing)) {
				if (left <= elapsed) delete playing[name];
				else playing[name] = left - elapsed;
			}
			channels.forEach((channel, index) => {
				const silent = channel.muted || (index === PADS_CHANNEL && !sounding);
				const target = silent ? 0 : live ? signal(index, channel.fader, now / 1000) : steady(channel.fader);
				channel.level = live ? Math.max(target, channel.level - elapsed * 1.6) : target;
			});
		};
		const observer = new IntersectionObserver(([entry]) => {
			cancelAnimationFrame(frame);
			if (entry?.isIntersecting) frame = requestAnimationFrame(draw);
		});
		observer.observe(node);
		return () => {
			observer.disconnect();
			cancelAnimationFrame(frame);
		};
	};

	function play(name: string, seconds: number) {
		if (name in playing) delete playing[name];
		else playing[name] = seconds;
	}
</script>

<div class="desk" {@attach run}>
	<svg viewBox={`${VIEW.x} ${VIEW.y} ${VIEW.w} ${VIEW.h}`} aria-hidden="true">
		<defs>
			<linearGradient id="{id}-body" x2="0" y2="1">
				<stop offset="0" stop-color="#2e2e2e" /><stop offset=".012" stop-color="#4b4b4b" /><stop offset=".042" stop-color="#303030" />
				<stop offset=".09" stop-color="#1b1b1b" /><stop offset=".97" stop-color="#151515" /><stop offset="1" stop-color="#060606" />
			</linearGradient>
			<linearGradient id="{id}-face" x2="0" y2="1">
				<stop offset="0" stop-color="#323232" /><stop offset=".2" stop-color="#2c2c2c" /><stop offset="1" stop-color="#292929" />
			</linearGradient>
			<linearGradient id="{id}-edge" x2="0" y2="1">
				<stop offset="0" stop-color="#555" /><stop offset=".5" stop-color="#3a3a3a" /><stop offset="1" stop-color="#4c4c4c" />
			</linearGradient>
			<linearGradient id="{id}-housing" x2="0" y2="1">
				<stop offset="0" stop-color="#474747" /><stop offset=".07" stop-color="#2d2d2d" /><stop offset=".93" stop-color="#242424" /><stop offset="1" stop-color="#101010" />
			</linearGradient>
			<linearGradient id="{id}-rim" x2="0" y2="1">
				<stop offset="0" stop-color="#6b6b6b" /><stop offset=".5" stop-color="#161616" /><stop offset="1" stop-color="#050505" />
			</linearGradient>
			<linearGradient id="{id}-bevel" x2="0" y2="1">
				<stop offset="0" stop-color="#5c5c5c" /><stop offset=".12" stop-color="#333" /><stop offset="1" stop-color="#1c1c1c" />
			</linearGradient>
			<linearGradient id="{id}-slot"><stop offset="0" stop-color="#141414" /><stop offset=".4" stop-color="#2f2f2f" /><stop offset=".75" stop-color="#464646" /><stop offset="1" stop-color="#1d1d1d" /></linearGradient>
			<linearGradient id="{id}-cap" x2="0" y2="1">
				<stop offset="0" stop-color="#d9d9d9" /><stop offset=".07" stop-color="#fdfdfd" /><stop offset=".86" stop-color="#fff" /><stop offset=".93" stop-color="#e4e4e4" /><stop offset="1" stop-color="#b9b9b9" />
			</linearGradient>
			<linearGradient id="{id}-scoop" x2="0" y2="1"><stop offset="0" stop-color="#9d9d9d" /><stop offset=".35" stop-color="#c4c4c4" /><stop offset="1" stop-color="#fbfbfb" /></linearGradient>
			<radialGradient id="{id}-knob"><stop offset="0" stop-color="#2c2c2c" /><stop offset=".62" stop-color="#1e1e1e" /><stop offset=".72" stop-color="#0d0d0d" /><stop offset="1" stop-color="#050505" /></radialGradient>
			<radialGradient id="{id}-pad" r=".72"><stop offset="0" stop-color="#fff" stop-opacity=".14" /><stop offset=".6" stop-color="#fff" stop-opacity=".3" /><stop offset="1" stop-color="#fff" stop-opacity=".42" /></radialGradient>
			<radialGradient id="{id}-key" r=".7"><stop offset="0" stop-color="#fff" stop-opacity=".42" /><stop offset="1" stop-color="#fff" stop-opacity="0" /></radialGradient>
			<linearGradient id="{id}-bank" x2="0" y2="1"><stop offset="0" stop-color="#f4f4f4" /><stop offset="1" stop-color="#b8b8b8" /></linearGradient>
			<clipPath id="{id}-clip"><path d={BODY} /></clipPath>
		</defs>

		<!-- Rear connectors, seen from above -->
		<g fill="#101010">
			<path d="M214 22l10-14h104l10 14zM388 22l10-14h104l10 14zM553 22l10-14h104l10 14zM716 22l10-14h104l10 14z" />
			<path d="M880 22v-5h52v5zM974 22v-8h46v8zM1048 22v-5h60v5zM1496 22v-5h110v5z" />
		</g>
		<path d="M1538 20c0-18 54-18 54 0z" fill="#d8291d" />

		<path d={BODY} fill="url(#{id}-body)" />
		<path d={FACE} fill="url(#{id}-face)" stroke="url(#{id}-edge)" stroke-width="2" />

		<text x="148" y="184" class="mark">OpenCaster</text>

		<!-- Record -->
		<circle cx="216" cy="402" r="56" fill="#0a0a0a" stroke="#3d3d3d" stroke-width="1.5" />
		<circle cx="216" cy="402" r="38.5" fill="#080808" stroke={lamp} stroke-width="23" />
		<text x="216" y="410" class="rec" style:fill={lamp}>REC</text>

		<!-- Display -->
		<rect x="337" y="88" width="741" height="437" rx="26" fill="url(#{id}-housing)" stroke="url(#{id}-rim)" stroke-width="2.5" />
		<rect x="349" y="120" width="717" height="389" rx="14" fill="#1a1a1a" stroke="url(#{id}-bevel)" stroke-width="5" />
		<rect x="354" y="130" width="706" height="373" rx="6" fill="#000" />
		<g class="picture">
			<text x="372" y="262" class="time" style:fill={recorder === 'ready' ? '#b4b4b4' : lamp}>{clock(recorded)}</text>
			{#each channels as channel, index (channel.label)}
				<g transform={`translate(${372 + 75 * index} 384)`}>
					<rect width="64" height="94" rx="5" fill="#242424" />
					<rect y={50 * (1 - channel.level)} width="64" height={94 - 50 * (1 - channel.level)} rx="5" fill={channel.muted ? '#6d6d6d' : channel.colour} />
					<rect x="-1" y={43 * (1 - channel.fader / 100)} width="66" height="7" rx="2" fill="#f4f4f4" />
					<text x="32" y="82" class="number">{channel.label}</text>
				</g>
			{/each}
		</g>

		<!-- Headphones -->
		<g class="figure"><text x="1184" y="139">1</text><text x="1321" y="139">2</text><text x="1459" y="139">3</text><text x="1597" y="139">4</text></g>
		<path d="M1381 139v-7a10 10 0 0 1 20 0v7" fill="none" stroke="#fff" stroke-width="2.500" />
		<rect x="1379" y="131" width="5" height="11" rx="2" fill="#fff" /><rect x="1398" y="131" width="5" height="11" rx="2" fill="#fff" />
		{#each KNOBS as knob (knob.x)}
			<g transform={`translate(${knob.x} 223)`}>
				<path d="M-56 0h-11M56 0h11M-28-48.500l-6-10M28-48.500l6-10M-28 48.500l-6 10M28 48.500l6 10" stroke="#fff" stroke-width="4" />
				<circle r="50" fill="#0a0a0a" />
				<circle r="44.5" fill="none" stroke={knob.colour} stroke-width="9" />
				<circle r="39" fill="url(#{id}-knob)" />
				<path d="M0-35v17" transform={`rotate(${knob.angle})`} stroke="#fff" stroke-width="3.500" />
			</g>
		{/each}

		<!-- Encoder -->
		<path d="M1095 401h90" stroke="#fff" stroke-width="3" />
		<circle cx="1253" cy="400" r="68" fill="#0a0a0a" />
		<circle cx="1253" cy="400" r="60.500" fill="none" stroke="#fff" stroke-width="13" />
		<circle cx="1253" cy="400" r="53" fill="url(#{id}-knob)" />
		<text x="1352" y="392" class="name">RØDECaster Pro II</text>
		<text x="1352" y="426" class="firmware">Simulated, firmware 1.7.7</text>

		<!-- Strips -->
		{#each desk as channel, index (channel.label)}
			<g transform={`translate(${centre(index)} 0)`}>
				<path d="M-81 562v823" stroke="#f4f4f4" stroke-width="2.500" />
				<rect x="-34" y="562" width="68" height="68" rx="5" fill={channel.colour} /><rect x="-34" y="562" width="68" height="68" rx="5" fill="url(#{id}-key)" stroke="#0007" stroke-width="2" />
				<rect x="-31.500" y="564.500" width="63" height="63" rx="4" fill="none" stroke="#fff" stroke-opacity=".28" stroke-width="2.500" />
				<rect x="-7" y="685" width="14" height="590" rx="7" fill="url(#{id}-slot)" />
				{#each MARKS as y, mark (mark)}
					{#if mark === 3}<rect x="-54" y={y - 4} width="26" height="8" rx="2" fill="#fff" />
					{:else if mark === 0 || mark === 10}<rect x="-46" y={y - 4} width="17" height="8" rx="2.500" fill="#fff" />
					{:else}<rect x="-46" y={y - 1.250} width="17" height="2.500" fill="#f0f0f0" />{/if}
				{/each}
				<g transform={`translate(0 ${capY(channel.fader)})`}>
					<rect x="-25" y="-50" width="64" height="120" rx="14" fill="#000" opacity=".28" />
					<rect x="-29" y="-60" width="58" height="120" rx="15" fill="url(#{id}-cap)" stroke="#0006" stroke-width="1" />
					<path d="M-25 0C-25-22-21-39 0-39S25-22 25 0z" fill="url(#{id}-scoop)" />
					<path d="M-29 0h17M12 0h17" stroke="#111" stroke-width="5" />
				</g>
				<g transform="translate(-35 1357)">
					<rect x="-26" y="-25.500" width="52" height="51" rx="4" fill={channel.listening ? '#3bea5c' : '#15662b'} stroke="#0008" stroke-width="2" />
					<path
						d="M-7 2C-11-12 8-15 10-4 11 3 4 4 3 9 1 14-5 13-5 8M-2 0C-3-7 5-8 5-3 5 0 2 1 0 3M-13-6v9M-18-3v4"
						fill="none"
						stroke={channel.listening ? '#0b2b12' : '#050505'}
						stroke-width="3"
						stroke-linecap="round"
					/>
				</g>
				<g transform="translate(37 1357)">
					<rect x="-26" y="-25.500" width="52" height="51" rx="4" fill={channel.muted ? '#ff4b40' : '#7d1f19'} stroke="#0008" stroke-width="2" />
					<path d="M-11-4h6l8-7v22l-8-7h-6zM-12-12L13 11" fill={channel.muted ? '#2b0604' : '#050505'} stroke={channel.muted ? '#2b0604' : '#050505'} stroke-width="3" stroke-linejoin="round" stroke-linecap="round" />
				</g>
			</g>
		{/each}

		<!-- Pads -->
		<rect x="1259" y="535" width="370" height="866" rx="14" fill="none" stroke="#fff" stroke-width="3" />
		{#each pads as pad, index (index)}
			{@const left = playing[pad.name]}
			<g transform={`translate(${padX(index)} ${padY(index)})`}>
				<rect width="142" height="142" rx="5" fill={pad.colour} />
				<rect width="142" height="142" rx="5" fill="url(#{id}-pad)" stroke="#0009" stroke-width="2" />
				<rect x="3" y="3" width="136" height="136" rx="4" fill="none" stroke="#fff" stroke-opacity=".3" stroke-width="3" />
				{#if left !== undefined}
					<rect x="5" y="5" width="132" height="132" rx="3" fill="#fff" fill-opacity=".35" stroke="#fff" stroke-width="8" />
				{/if}
			</g>
		{/each}
		<path d="M1351 1275v17a8 8 0 0 0 8 8h181a8 8 0 0 0 8-8v-17M1446 1300v55M1401 1355h88" fill="none" stroke="#fff" stroke-width="2.500" />
		<rect x="1307" y="1331" width="88" height="51" rx="4" fill="url(#{id}-bank)" /><rect x="1495" y="1331" width="88" height="51" rx="4" fill="url(#{id}-bank)" />
		<path d="M1356 1346l-11 10.500 11 10.500M1534 1346l11 10.500-11 10.500" fill="none" stroke="#111" stroke-width="3.500" />

		{#each Object.entries(OUTLINES) as [part, outline] (part)}
			<g class={['pointer', lit === part && 'on']} clip-path="url(#{id}-clip)">
				<path d={`M0 0H1800V1500H0z${outline}`} fill-rule="evenodd" fill="#0c0c0c" fill-opacity=".72" />
				<path d={outline} fill="none" stroke="#fff" stroke-width="5" />
			</g>
		{/each}
	</svg>

	<div class="controls" role="group" aria-label="Simulated console">
		<button
			type="button"
			class="round"
			style={area(160, 346, 112, 112)}
			aria-label={{ ready: 'Record', recording: 'Pause the recording', paused: 'Resume the recording' }[recorder]}
			onclick={() => (recorder = recorder === 'recording' ? 'paused' : 'recording')}
		></button>
		{#each desk as channel, index (channel.label)}
			{@const x = centre(index)}
			<button type="button" style={area(x - 40, 556, 80, 80)} aria-label={`Change the colour of ${channel.name}`} onclick={() => (channel.colour = nextColour(channel.colour))}></button>
			<input type="range" min="0" max="100" style={area(x - 60, 651, 120, 656)} bind:value={channel.fader} aria-label={`${channel.name} fader`} />
			<button type="button" style={area(x - 66, 1326, 63, 63)} aria-label={`Listen to ${channel.name}`} aria-pressed={channel.listening} onclick={() => (channel.listening = !channel.listening)}></button>
			<button type="button" style={area(x + 6, 1326, 63, 63)} aria-label={`Mute ${channel.name}`} aria-pressed={channel.muted} onclick={() => (channel.muted = !channel.muted)}></button>
		{/each}
		{#each pads as pad, index (index)}
			<button type="button" style={area(padX(index), padY(index), 142, 142)} title={pad.name} aria-label={`Pad ${index + 1}, ${pad.name}`} aria-pressed={pad.name in playing} onclick={() => play(pad.name, pad.seconds)}></button>
		{/each}
		<button type="button" style={area(1301, 1325, 100, 63)} aria-label="Previous bank" onclick={() => (bank = (bank + BANKS.length - 1) % BANKS.length)}></button>
		<button type="button" style={area(1489, 1325, 100, 63)} aria-label="Next bank" onclick={() => (bank = (bank + 1) % BANKS.length)}></button>
	</div>
</div>
<p class="legend">
	<span>A drawing you can play with.</span>
	<button type="button" aria-pressed={!moving} onclick={() => (moving = !moving)}>{moving ? 'Stop the meters' : 'Start the meters'}</button>
</p>

<style>
	.desk {
		position: relative;
		container-type: inline-size;
		user-select: none;
	}

	svg {
		display: block;
		width: 100%;
		height: auto;
	}

	text {
		fill: #fff;
		font-family: var(--text);
	}

	.mark {
		font-size: 27px;
		font-weight: 600;
		letter-spacing: -0.5px;
	}

	.rec {
		font-size: 21px;
		font-weight: 700;
		text-anchor: middle;
	}

	.picture .time {
		font-size: 128px;
		font-weight: 700;
		letter-spacing: -4px;
		font-variant-numeric: tabular-nums;
	}

	.picture .number {
		fill: #0a0a0a;
		font-size: 32px;
		font-weight: 700;
		text-anchor: middle;
	}

	.figure text {
		font-size: 24px;
		font-weight: 600;
		text-anchor: middle;
	}

	.name {
		font-size: 34px;
		font-weight: 600;
	}

	.firmware {
		font-size: 21px;
	}

	.pointer {
		opacity: 0;
		transition: opacity 170ms;
	}

	.pointer.on {
		opacity: 1;
	}

	.desk:hover .pointer,
	.desk:focus-within .pointer {
		opacity: 0;
	}

	.controls > * {
		position: absolute;
		margin: 0;
		padding: 0;
		border: 0;
		border-radius: 4px;
		background: none;
	}

	.controls > :focus-visible {
		outline: 3px solid #fff;
		outline-offset: 2px;
		box-shadow: 0 0 0 7px #000;
	}

	.controls > button:active {
		background: #0005;
	}

	.controls > .round {
		border-radius: 50%;
	}

	input {
		appearance: none;
		writing-mode: vertical-lr;
		direction: rtl;
		cursor: ns-resize;
		touch-action: none;
	}

	input::-webkit-slider-runnable-track {
		background: none;
	}

	input::-moz-range-track {
		background: none;
	}

	input::-webkit-slider-thumb {
		appearance: none;
		width: 7.24cqi;
		height: 7.24cqi;
		background: none;
	}

	input::-moz-range-thumb {
		width: 7.24cqi;
		height: 7.24cqi;
		border: 0;
		background: none;
	}

	@media (pointer: coarse) {
		input {
			touch-action: pan-y;
		}
	}

	.legend {
		display: flex;
		justify-content: space-between;
		gap: 0.25rem 1rem;
		max-width: none;
		margin-top: 0.5rem;
		font-size: 0.875rem;
		color: var(--ink-2);
	}

	.legend button {
		flex: none;
		padding: 0;
		border: 0;
		background: none;
		text-decoration: underline;
		text-decoration-thickness: 1px;
		text-underline-offset: 0.2em;
	}
</style>
