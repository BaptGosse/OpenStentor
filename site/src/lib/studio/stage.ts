import {
	Color,
	DirectionalLight,
	GLSL3,
	HalfFloatType,
	LinearFilter,
	Matrix4,
	Mesh,
	type MeshBasicMaterial,
	NeutralToneMapping,
	OrthographicCamera,
	PCFShadowMap,
	PerspectiveCamera,
	PlaneGeometry,
	PMREMGenerator,
	RawShaderMaterial,
	Scene,
	Vector3,
	Vector4,
	WebGLRenderer,
	WebGLRenderTarget
} from 'three';
import type { DeskState } from '#lib/desk.svelte.ts';
import { capY, createModel, createRoom, glassAt, TILT, type Lamp, type Model } from './model.ts';
import { drawDisplay, GLASS, lampOf } from './paint.ts';
import { Pace } from './pace.ts';
import { Ring } from './ring.ts';
import type { Shot } from './shot.ts';
import { Table } from './table.ts';
import { toX, toZ, UNIT, VIEW } from './shapes.ts';

/** What the scroll makes the console do, over what the visitor does with it. */
export interface Act {
	faders: (number | null)[];
	press: number[];
	knobs: number[];
	/** How awake each channel is, from 0 to 1: its key and its level. */
	awake: number[];
	/** The same for each pad, and colours that take the place of those of the six keys, then of the eight pads. */
	lit: number[];
	colours: string[];
}

interface Options {
	maxRatio?: number;
	/** For a phone or a tablet: simpler materials, smaller textures and shadows. */
	light?: boolean;
	/** Draws even without a real GPU. */
	anyMachine?: boolean;
	/** The dark studio. */
	night?: boolean;
}

interface Studio {
	/** The lamp that throws shadows, where it is, and the room with its soft boxes. */
	sun: number;
	at: [number, number, number];
	room: number;
	/** How much the lamps light the console around them, and how much the display reflects the room. */
	glow: number;
	glass: number;
	/** The light of the narrow strips on its rounded edges. */
	edges: number;
	/** How much more light the white caps give back: they stay white where everything else is black. */
	whites: number;
	/** The shadow of the console on the table, and the light of its lamps there. */
	shade: number;
	spill: number;
}

const STUDIOS: Record<'day' | 'night', Studio> = {
	day: { sun: 1.1, at: [-7, 20, -11], room: 1, glow: 1, glass: 1, edges: 0, whites: 1, shade: 1, spill: 0 },
	night: { sun: 1, at: [-9, 18, -13], room: 1, glow: 1.35, glass: 0.6, edges: 1.15, whites: 3, shade: 0.8, spill: 0.04 }
};

/** The picture of a room that the materials reflect. */
function surround(renderer: WebGLRenderer, night: boolean): WebGLRenderTarget {
	const room = createRoom(night);
	const generator = new PMREMGenerator(renderer);
	const environment = generator.fromScene(room.scene, 0.02);
	room.dispose();
	generator.dispose();
	return environment;
}

/** Lets the page answer before the next piece of work. */
const pause = () => {
	const { scheduler } = globalThis as { scheduler?: { yield?: () => Promise<void> } };
	return scheduler?.yield?.() ?? new Promise<void>((done) => setTimeout(done));
};

const LAMPS = 33;

const GLOW_VERTEX = 'in vec3 position;\nout vec2 at;\nvoid main() { at = position.xy * 0.5 + 0.5; gl_Position = vec4(position.xy, 0.0, 1.0); }';
const GLOW_FRAGMENT = `precision highp float;
in vec2 at;
out vec4 light;
uniform vec4 places[${LAMPS}];
uniform vec3 colours[${LAMPS}];
void main() {
	vec2 p = (at - 0.5) * vec2(${(VIEW.w / UNIT).toFixed(3)}, ${(VIEW.h / UNIT).toFixed(3)});
	vec3 sum = vec3(0.0);
	for (int i = 0; i < ${LAMPS}; i++) {
		vec2 d = max(abs(p - places[i].xy) - places[i].zw, 0.0);
		float q = length(d) / 0.34;
		sum += colours[i] / (1.0 + q * q * 1.6 + q * q * q * 0.5);
	}
	light = vec4(sum, 1.0);
}`;

/** How squarely the camera looks at the glass, from 0 along it to 1 from straight in front of it. */
const facing = ({ elevation, azimuth }: Shot) => {
	const [e, a, lean] = [(elevation * Math.PI) / 180, (azimuth * Math.PI) / 180, (TILT * Math.PI) / 180];
	return Math.max(0, Math.sin(e) * Math.cos(lean) + Math.cos(e) * Math.cos(a) * Math.sin(lean));
};

export class Stage {
	readonly ring = new Ring();
	/** Size of the names of the applications on the console: larger where the console is drawn smaller. */
	lettering = 1;
	readonly act: Act = { faders: [], press: [], knobs: [], awake: [], lit: [], colours: [] };
	readonly #renderer: WebGLRenderer;
	readonly #scene = new Scene();
	readonly #camera = new PerspectiveCamera(17, 1, 1, 400);
	readonly #model: Model;
	readonly #sun = new DirectionalLight('#ffffff', 1);
	readonly #glowTarget = new WebGLRenderTarget(332, 292, { type: HalfFloatType, minFilter: LinearFilter, magFilter: LinearFilter, depthBuffer: false });
	readonly #glowScene = new Scene();
	readonly #glowCamera = new OrthographicCamera(-1, 1, 1, -1, 0, 1);
	readonly #places = Array.from({ length: LAMPS }, () => new Vector4());
	readonly #colours = Array.from({ length: LAMPS }, () => new Vector3());
	readonly #lamps: Lamp[];
	readonly #desk: DeskState;
	readonly #names: string[];
	readonly #cleanup: (() => void)[] = [];
	readonly #matrix = new Matrix4();
	readonly #v = new Vector3();
	#width = 1;
	#height = 1;
	#distance = 1;
	#last = '';
	#pictured = 0;
	#pictureKey = '';
	#now = -1;
	#ratio = 1;
	#resized = false;
	readonly #pace: Pace;
	readonly #rooms: Partial<Record<keyof typeof STUDIOS, WebGLRenderTarget>> = {};
	#table: Table | undefined;
	#night: boolean | undefined;
	/** The studio has changed since the last picture. */
	#relit = false;

	/** Builds everything a part at a time, so that the page keeps answering meanwhile. */
	static async create(canvas: HTMLCanvasElement, desk: DeskState, names: string[] = [], options: Options = {}): Promise<Stage> {
		const { light = false, anyMachine = false, night = false } = options;
		const renderer = new WebGLRenderer({ canvas, antialias: true, alpha: true, powerPreference: 'high-performance', failIfMajorPerformanceCaveat: !anyMachine });
		await pause();
		const model = await createModel(Math.min(light ? 4 : 8, renderer.capabilities.getMaxAnisotropy()), names, light, pause);
		await pause();
		const environment = surround(renderer, night);
		await pause();
		return new Stage(renderer, model, environment, desk, names, options);
	}

	private constructor(renderer: WebGLRenderer, model: Model, environment: WebGLRenderTarget, desk: DeskState, names: string[], { maxRatio = 1.75, light = false, night = false }: Options) {
		this.#desk = desk;
		this.#names = names;
		this.#pace = new Pace(maxRatio);
		this.#renderer = renderer;
		this.#model = model;
		renderer.toneMapping = NeutralToneMapping;
		renderer.shadowMap.enabled = true;
		renderer.shadowMap.type = PCFShadowMap;
		renderer.shadowMap.autoUpdate = false;

		const { lamps } = model;
		this.#lamps = [lamps.display, lamps.record, ...lamps.keys, ...lamps.pads, ...lamps.listen, ...lamps.mute, ...lamps.rings, lamps.encoder];
		this.#lamps.forEach((lamp, i) => this.#places[i]?.set(toX(lamp.x), toZ(lamp.y), lamp.w / 2 / UNIT, lamp.h / 2 / UNIT));
		this.#scene.add(this.#model.root, this.ring.mesh);

		this.#rooms[night ? 'night' : 'day'] = environment;

		const sun = this.#sun;
		sun.castShadow = true;
		sun.shadow.mapSize.setScalar(light ? 1024 : 2048);
		sun.shadow.radius = light ? 3 : 5;
		sun.shadow.bias = -0.0006;
		sun.shadow.normalBias = 0.02;
		Object.assign(sun.shadow.camera, { left: -11, right: 11, top: 11, bottom: -11, near: 5, far: 45 });
		this.#scene.add(sun);

		const quad = new PlaneGeometry(2, 2);
		const material = new RawShaderMaterial({
			glslVersion: GLSL3,
			vertexShader: GLOW_VERTEX,
			fragmentShader: GLOW_FRAGMENT,
			uniforms: { places: { value: this.#places }, colours: { value: this.#colours } },
			depthTest: false
		});
		this.#glowScene.add(new Mesh(quad, material));
		this.#model.lights.glow.value = this.#glowTarget.texture;

		this.light(night);

		this.#cleanup.push(() => {
			for (const room of Object.values(this.#rooms)) room.dispose();
			this.#table?.dispose();
			quad.dispose();
			material.dispose();
			this.#glowTarget.dispose();
			sun.dispose();
			this.ring.dispose();
			this.#model.dispose();
			renderer.dispose();
		});
	}

	/** Leaves the ring alone. */
	hideConsole() {
		this.#model.root.visible = false;
	}

	/** Lights the studio for a light or for a dark page. Nothing is built again but the room, the first time, and the next picture shows it. */
	light(night: boolean) {
		if (this.#night === night) return;
		this.#night = night;
		const name = night ? 'night' : 'day';
		const { texture } = (this.#rooms[name] ??= surround(this.#renderer, night));
		this.#scene.environment = this.#model.lamps.display.material.envMap = texture;
		this.#sun.position.set(...STUDIOS[name].at);
		this.#model.dress(night);
		this.#model.lights.whites.value = STUDIOS[name].whites;
		this.ring.light(night);
		if (night && !this.#table) {
			const { map } = this.#model.shadow.material as MeshBasicMaterial;
			if (map) this.#model.root.add((this.#table = new Table(map, this.#places, this.#colours, this.#model.shadow)).mesh);
		}
		this.#model.shadow.visible = !night;
		if (this.#table) this.#table.mesh.visible = night;
		this.#renderer.shadowMap.needsUpdate = this.#relit = true;
	}

	/** Compiles the materials before the first frame, without blocking the page. */
	async ready(): Promise<void> {
		await this.#renderer.compileAsync(this.#scene, this.#camera);
	}

	/** Takes effect with the next picture, so that the canvas is never seen empty. */
	resize(width: number, height: number, ratio = Math.min(devicePixelRatio, this.#pace.limit)) {
		this.#resized ||= width !== this.#width || height !== this.#height || ratio !== this.#ratio;
		this.#width = width;
		this.#height = height;
		this.#ratio = ratio;
		this.#last = '';
	}

	#aim(shot: Shot) {
		const camera = this.#camera;
		const { PI } = Math;
		const e = (shot.elevation * PI) / 180;
		const a = (shot.azimuth * PI) / 180;
		const distance = this.#height / (2 * Math.tan((shot.lens * PI) / 360) * shot.zoom * UNIT);
		this.#distance = distance;
		const back = new Vector3(Math.sin(a) * Math.cos(e), Math.sin(e), Math.cos(a) * Math.cos(e));
		const up = new Vector3(-Math.sin(a) * Math.sin(e), Math.cos(e), -Math.cos(a) * Math.sin(e));
		const right = new Vector3(Math.cos(a), 0, -Math.sin(a));
		camera.quaternion.setFromRotationMatrix(this.#matrix.makeBasis(right, up, back));
		camera.position.set(toX(shot.x), shot.lift / UNIT, toZ(shot.y)).addScaledVector(back, distance);
		camera.fov = shot.lens;
		camera.aspect = this.#width / this.#height;
		camera.near = Math.max(0.2, distance - 16);
		camera.far = distance + 60;
		camera.updateProjectionMatrix();
		camera.projectionMatrix.elements[8] = -((2 * shot.left) / this.#width - 1);
		camera.projectionMatrix.elements[9] = -(1 - (2 * shot.top) / this.#height);
		camera.projectionMatrixInverse.copy(camera.projectionMatrix).invert();
		camera.updateMatrixWorld();
	}

	/** Brings the model to the state of the desk. Returns whether something moved. */
	#follow(shot: Shot, elapsed: number, now: number, instant: boolean): boolean {
		const { lamps, caps, padParts, knobs } = this.#model;
		const { faders, press, knobs: angles, awake, lit, colours } = this.act;
		const desk = this.#desk;
		const ease = instant ? 1 : 1 - Math.exp(-elapsed * 14);
		let moved = this.#relit;
		this.#relit = false;
		const shade = () => (moved = this.#renderer.shadowMap.needsUpdate = true);
		caps.forEach((cap, i) => {
			const z = toZ(capY(faders[i] ?? desk.channels[i]?.fader ?? 0));
			if (Math.abs(cap.position.z - z) < 0.0005) return;
			cap.position.z = z;
			shade();
		});
		padParts.forEach((pad, i) => {
			const y = -0.085 * (press[i] ?? 0);
			if (Math.abs(pad.position.y - y) < 0.0005) return;
			pad.position.y = y;
			shade();
		});
		knobs.forEach((knob, i) => {
			const turn = (-(angles[i] ?? 0) * Math.PI) / 180;
			if (Math.abs(knob.rotation.y - turn) < 0.0005) return;
			knob.rotation.y = turn;
			moved = true;
		});
		const set = (lamp: Lamp, colour: string, level: number, white: number) => {
			const target = TINT.set(colour).lerp(WHITE, white);
			const { colour: c } = lamp;
			const change = Math.abs(lamp.level - level) + Math.abs(c.r - target.r) + Math.abs(c.g - target.g) + Math.abs(c.b - target.b);
			if (change < 0.004) return;
			lamp.level += (level - lamp.level) * ease;
			c.lerp(target, ease);
			moved = true;
		};
		const breathe = desk.recorder === 'recording' ? 0.8 + 0.2 * Math.sin(now * 4) : 1;
		set(lamps.record, lampOf(desk.recorder), shot.record * breathe, 0);
		set(lamps.display, '#ffffff', shot.display, 0);
		desk.channels.slice(0, 6).forEach((channel, i) => {
			const [key, listen, mute] = [lamps.keys[i], lamps.listen[i], lamps.mute[i]];
			if (key) set(key, colours[i] ?? channel.colour, shot.keys * (awake[i] ?? 1), 0.1);
			if (listen) set(listen, channel.listening ? '#3bea5c' : '#15702f', shot.switches, 0);
			if (mute) set(mute, channel.muted ? '#ff4b40' : '#86221b', shot.switches, 0);
		});
		desk.pads.forEach((pad, i) => {
			const lamp = lamps.pads[i];
			if (!lamp) return;
			const on = Math.max(press[i] ?? 0, pad.name in desk.playing ? 1 : 0);
			const level = shot.pads * (lit[i] ?? 1);
			set(lamp, colours[6 + i] ?? pad.colour, level + on * (1.3 - level), 0.03 + 0.16 * on);
		});
		lamps.rings.forEach((ring, i) => set(ring, RING_COLOURS[i] ?? '#fff', shot.rings, 0));
		set(lamps.encoder, '#ffffff', shot.encoder, 0);

		if (moved) {
			this.#lamps.forEach((lamp, i) => {
				lamp.material.emissive.copy(lamp.colour);
				lamp.material.emissiveIntensity = lamp.shine * lamp.level;
				const power = lamp.level * lamp.spill * this.#studio.glow;
				this.#colours[i]?.set(lamp.colour.r * power, lamp.colour.g * power, lamp.colour.b * power);
			});
			lamps.display.material.emissive.set('#ffffff');
		}
		return moved;
	}

	get #studio() {
		return STUDIOS[this.#night ? 'night' : 'day'];
	}

	#paint(now: number, instant: boolean): boolean {
		if (!instant && now - this.#pictured < 1 / 24) return false;
		const { recorder, recorded } = this.#desk;
		const channels = this.#desk.channels.map((channel, i) => ({ ...channel, level: channel.level * (this.act.awake[i] ?? 1) }));
		const { levels } = this.ring;
		const key = `${channels.map((c) => `${c.level.toFixed(2)}${c.colour}`).join()}${recorder}${Math.floor(recorded)}${Array.from(levels, (l) => l.toFixed(2)).join()}`;
		if (key === this.#pictureKey) return false;
		this.#pictureKey = key;
		this.#pictured = now;
		drawDisplay(this.#model.picture, this.#model.pictureScale, { channels, names: this.#names, recorder, recorded, levels });
		this.#model.pictureTexture.needsUpdate = true;
		return true;
	}

	/** Draws the scene if anything changed since the last call. */
	render(shot: Shot, elapsed: number, now: number, instant = false): boolean {
		const key = Object.values(shot).map((v: number) => v.toFixed(4)).join();
		const moved = this.#follow(shot, elapsed, now, instant);
		const painted = shot.display > 0.02 && this.#paint(now, instant);
		const living = now !== this.#now && (shot.ringAlpha > 0.002 || shot.sound > 0.002);
		if (!moved && !painted && !living && key === this.#last) return false;
		this.#last = key;
		this.#now = now;
		if (this.#resized) {
			this.#renderer.setPixelRatio(this.#ratio);
			this.#renderer.setSize(this.#width, this.#height, false);
			this.#resized = false;
		}
		this.#aim(shot);
		this.ring.set({
			time: now,
			gather: shot.ringGather,
			lines: shot.ringLines,
			alpha: shot.ringAlpha,
			bold: shot.ringLaid
		});
		this.ring.place(
			this.#camera,
			{
				left: shot.ringLeft,
				top: shot.ringTop,
				radius: shot.ringRadius,
				laid: shot.ringLaid,
				x: toX(shot.ringX),
				y: shot.ringLift / UNIT,
				z: toZ(shot.ringY),
				around: shot.ringAround / UNIT,
				tilt: shot.ringTilt,
				turn: shot.ringTurn
			},
			this.#width,
			this.#height,
			this.#distance + 14
		);
		this.#model.lamps.display.material.envMapIntensity = (0.03 + 0.32 * (1 - facing(shot) ** 2)) * shot.studio * this.#studio.glass;
		this.#model.sound.move(shot.sound, now, { x: shot.comeX, y: shot.comeY, z: shot.comeZ, loud: shot.comeLoud });
		for (const name of this.#model.names) {
			(name.material as MeshBasicMaterial).opacity = shot.names;
			name.scale.setScalar(this.lettering);
		}
		(this.#model.shadow.material as MeshBasicMaterial).opacity = 0.4 + 0.6 * Math.min(1, (90 - shot.elevation) / 30);
		this.#table?.set(this.#studio.shade, this.#studio.spill);
		this.#scene.environmentIntensity = (0.02 + 0.98 * shot.studio) * this.#studio.room;
		this.#scene.environmentRotation.y = this.#model.lamps.display.material.envMapRotation.y = (shot.sweep * Math.PI) / 180;
		this.#model.lights.edges.value = this.#studio.edges * shot.studio;
		this.#sun.intensity = this.#studio.sun * shot.studio;
		if (moved) {
			this.#renderer.setRenderTarget(this.#glowTarget);
			this.#renderer.render(this.#glowScene, this.#glowCamera);
			this.#renderer.setRenderTarget(null);
			if (this.#night) this.#table?.update(this.#renderer);
		}
		this.#renderer.render(this.#scene, this.#camera);
		return true;
	}

	/**
	 * Draws a few pictures that nobody sees, and looks for a resolution at which they come in time. Returns false when
	 * there is none. The shortest of three times counts: the others say what else the computer is doing.
	 */
	async rehearse(shots: Shot[], width: number, height: number): Promise<boolean> {
		const gl = this.#renderer.getContext();
		const pixel = new Uint8Array(4);
		let now = 1;
		const time = (shot: Shot) => {
			const start = performance.now();
			this.#last = '';
			this.render(shot, 1 / 60, (now += 0.05));
			gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel);
			return (performance.now() - start) / 1000;
		};
		for (;;) {
			this.resize(width, height);
			let worst = 0;
			for (const shot of shots) {
				time(shot);
				await pause();
				const times = [time(shot), time(shot), time(shot)];
				worst = Math.max(worst, Math.min(...times));
				await pause();
			}
			this.#pictured = 0;
			this.#pictureKey = '';
			if (!this.#pace.try(worst, this.#ratio)) return !this.#pace.lost;
		}
	}

	/** Follows the time between two pictures. Returns false when the device has not been able to follow for several seconds. */
	measure(elapsed: number): boolean {
		if (this.#pace.note(elapsed, this.#ratio)) this.resize(this.#width, this.#height);
		return !this.#pace.lost;
	}

	/** Where a point of the drawing lands on the stage, in CSS pixels. */
	locate(x: number, y: number, height = 0): { x: number; y: number } {
		const v = this.#v.set(toX(x), height, toZ(y)).project(this.#camera);
		return { x: ((v.x + 1) / 2) * this.#width, y: ((1 - v.y) / 2) * this.#height };
	}

	/** The four corners of the picture on the display, clockwise from the top left. */
	display() {
		const at = (x: number, y: number) => this.locate(x, y, glassAt(y) / UNIT);
		const [x, y, r, b] = [GLASS.x, GLASS.y, GLASS.x + GLASS.w, GLASS.y + GLASS.h];
		return [at(x, y), at(r, y), at(r, b), at(x, b)] as const;
	}

	/** The point of the drawing under a point of the stage. */
	pick(left: number, top: number): { x: number; y: number } | null {
		const v = this.#v.set((2 * left) / this.#width - 1, 1 - (2 * top) / this.#height, 0.5).unproject(this.#camera);
		const origin = this.#camera.position;
		const direction = v.sub(origin);
		if (direction.y >= 0) return null;
		const t = (0.15 - origin.y) / direction.y;
		return { x: (origin.x + direction.x * t) * UNIT + VIEW.x + VIEW.w / 2, y: (origin.z + direction.z * t) * UNIT + VIEW.y + VIEW.h / 2 };
	}

	dispose() {
		for (const clean of this.#cleanup) clean();
		this.#renderer.forceContextLoss();
	}
}

const TINT = new Color();
const WHITE = new Color('#ffffff');
const RING_COLOURS = ['#ff5cf0', '#4bef5c', '#49b4ff', '#ffa24a'];
