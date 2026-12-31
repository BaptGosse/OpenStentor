import { DoubleSide, Euler, GLSL3, Mesh, PlaneGeometry, Quaternion, RawShaderMaterial, Vector3, type PerspectiveCamera } from 'three';
import { COLOURS } from './colours.ts';

export const BARS = COLOURS.length;

const VERTEX = `in vec3 position;
uniform mat4 modelViewMatrix;
uniform mat4 projectionMatrix;
out vec2 at;
void main() { at = position.xy; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }`;

/* Lengths are in radii of the ring, whose middle line is at 1. */
const FRAGMENT = `precision highp float;
in vec2 at;
out vec4 paint;
uniform vec3 colours[${BARS}];
uniform float levels[${BARS}];
uniform float time;
uniform float gather;
uniform float lines;
uniform float alpha;
uniform float bold;
uniform float night;
const float PI = 3.14159265;
const float FINE = 11.0;
const float STEP = 0.4333;
const float FIRST = -0.2452;

float level(float bar) {
	float b = clamp(bar, 0.0, ${BARS - 1}.0);
	int i = int(b);
	int j = min(i + 1, ${BARS - 1});
	return mix(levels[i], levels[j], smoothstep(0.0, 1.0, b - float(i)));
}

float line(float r, float at, float width, float px) {
	return smoothstep(width + px, width - px * 0.2, abs(r - at));
}

float ink(float r, float turn, float px) {
	float bar = turn / STEP;
	float inside = smoothstep(-0.56, -0.5, bar) * smoothstep(${BARS}.0 - 0.44, ${BARS}.0 - 0.5, bar);
	float group = clamp(floor(bar + 0.5), 0.0, ${BARS - 1}.0);
	float local = bar - group;
	float limit = floor(FINE * 0.5);
	float fine = clamp(floor(local * FINE + 0.5), -limit, limit);
	float centre = fine / FINE;
	float wave = 0.5 + 0.5 * sin(time * 1.7 + group * 1.9 + fine * 0.9);
	float force = level(group + centre);
	float size = 0.05 + force * (0.2 + 0.22 * wave);
	float width = 0.0052 + 0.009 * bold;
	float side = (local - centre) * STEP * r;
	float along = clamp(r, 1.02, 1.02 + size);
	float d = length(vec2(side, r - along));
	float total = smoothstep(width + px, width - px * 0.2, d);
	float pull = abs(gather);
	float away = step(gather, -0.001);
	for (int k = 0; k < 4; k++) {
		float f = float(k);
		float move = fract(f * 0.25 - sign(gather) * time * 0.11);
		float still = 0.965 - f * 0.055 - 0.02 * level(bar) * (1.0 - f * 0.2);
		float to = mix(still, away > 0.5 ? mix(1.04, 1.68, move) : mix(0.16, 1.0, move), pull);
		float strength = mix(0.85 - f * 0.17, sin(move * PI) * 0.9, pull);
		float edge = 0.34 * f;
		float arc = mix(smoothstep(edge - 0.55, edge - 0.3, bar) * smoothstep(${BARS}.0 - 0.45 - edge, ${BARS}.0 - 0.7 - edge, bar), 1.0, pull);
		total = max(total, line(r, to, (0.0022 + 0.0016 * (1.0 - f * 0.2)) * (1.0 + away * bold), px) * strength * arc * lines);
	}
	return total * mix(inside, 1.0, pull);
}

void main() {
	float r = length(at);
	if (r > 1.7 || r < 0.05) discard;
	float turn = atan(-at.y, at.x) - FIRST;
	if (turn < -STEP * 0.5 - 0.5) turn += 2.0 * PI;
	float px = fwidth(r) * 0.9;
	float bar = turn / STEP;
	float c = clamp(bar, 0.0, ${BARS - 1}.0);
	int i = min(int(c), ${BARS - 1});
	int j = min(i + 1, ${BARS - 1});
	vec3 hue = mix(colours[i], colours[j], smoothstep(0.0, 1.0, c - float(i)));
	float cover = ink(r, turn, px);
	if (night > 0.5) {
		/* Light, not ink. The deep blues and violets need a little white to shine as much as the others. */
		float dim = 1.0 - dot(hue, vec3(0.2126, 0.7152, 0.0722));
		paint = vec4(mix(hue, vec3(1.0), 0.06 + 0.2 * dim * dim) * cover, cover) * alpha;
		return;
	}
	vec3 absorbed = cover * (1.0 - hue);
	float a = max(absorbed.r, max(absorbed.g, absorbed.b));
	vec3 premultiplied = a - absorbed;
	paint = vec4(premultiplied, a) * alpha;
}`;

export interface RingPose {
	/** Middle and radius on screen, in CSS pixels. */
	left: number;
	top: number;
	radius: number;
	/** 0 faces the visitor; 1 lies on the console, around the point below. */
	laid: number;
	x: number;
	y: number;
	z: number;
	around: number;
	/** Degrees: 0 is flat on the table, 90 stands up and faces the front; then it turns around. */
	tilt: number;
	turn: number;
}

export class Ring {
	readonly mesh: Mesh;
	readonly levels = new Float32Array(BARS);
	readonly #uniforms;
	readonly #flat = new Quaternion();
	readonly #angles = new Euler(0, 0, 0, 'YXZ');
	readonly #p = new Vector3();
	readonly #q = new Vector3();

	constructor() {
		const hue = COLOURS.flatMap((c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16) / 255));
		this.#uniforms = {
			colours: { value: hue },
			levels: { value: this.levels },
			time: { value: 0 },
			gather: { value: 0 },
			lines: { value: 1 },
			alpha: { value: 1 },
			bold: { value: 0 },
			night: { value: 0 }
		};
		const material = new RawShaderMaterial({
			glslVersion: GLSL3,
			vertexShader: VERTEX,
			fragmentShader: FRAGMENT,
			uniforms: this.#uniforms,
			transparent: true,
			premultipliedAlpha: true,
			depthWrite: false,
			side: DoubleSide
		});
		this.mesh = new Mesh(new PlaneGeometry(3.4, 3.4), material);
		this.mesh.frustumCulled = false;
	}

	/** On paper the ring is printed in ink. At night it is made of light. */
	light(night: boolean) {
		this.#uniforms.night.value = night ? 1 : 0;
	}

	set(values: { time: number; gather: number; lines: number; alpha: number; bold: number }) {
		for (const [name, value] of Object.entries(values)) this.#uniforms[name as keyof typeof values].value = value;
		this.mesh.visible = values.alpha > 0.002;
	}

	place(camera: PerspectiveCamera, pose: RingPose, width: number, height: number, depth: number) {
		const { mesh } = this;
		const centre = this.#p.set((2 * pose.left) / width - 1, 1 - (2 * pose.top) / height, 0.5).unproject(camera).sub(camera.position);
		const forward = this.#q.set(0, 0, -1).applyQuaternion(camera.quaternion);
		centre.multiplyScalar(depth / centre.dot(forward)).add(camera.position);
		const scale = (pose.radius * 2 * depth * Math.tan((camera.fov * Math.PI) / 360)) / height;
		this.#flat.setFromEuler(this.#angles.set(((pose.tilt - 90) * Math.PI) / 180, (pose.turn * Math.PI) / 180, 0));
		mesh.renderOrder = pose.laid < 0.5 ? -2 : 5;
		mesh.position.lerpVectors(centre, this.#q.set(pose.x, pose.y, pose.z), pose.laid);
		mesh.quaternion.slerpQuaternions(camera.quaternion, this.#flat, pose.laid);
		mesh.scale.setScalar(Math.exp(Math.log(scale) * (1 - pose.laid) + Math.log(pose.around) * pose.laid));
	}

	dispose() {
		this.mesh.geometry.dispose();
		(this.mesh.material as RawShaderMaterial).dispose();
	}
}
