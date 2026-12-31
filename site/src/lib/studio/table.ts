import { CustomBlending, GLSL3, HalfFloatType, LinearFilter, Mesh, type Object3D, OneFactor, OneMinusSrcAlphaFactor, OrthographicCamera, PlaneGeometry, RawShaderMaterial, Scene, WebGLRenderTarget, type Texture, type Vector3, type Vector4, type WebGLRenderer } from 'three';
import { lay } from './shapes.ts';

/** Size of the part of the table that the console shades and lights, in units of the scene, and how far in front of its middle it is. */
export const TABLE = { w: 26.2, d: 24.6, z: 0.35 };

const SPREAD = `in vec3 position;
out vec2 at;
void main() { at = position.xy * 0.5 + 0.5; gl_Position = vec4(position.xy, 0.0, 1.0); }`;

/** The light of every lamp, far from it: it comes over the edge of the console and dies on the table. */
const spread = (lamps: number) => `precision highp float;
in vec2 at;
out vec4 light;
uniform vec4 places[${lamps}];
uniform vec3 colours[${lamps}];
void main() {
	vec2 p = (at - 0.5) * vec2(${TABLE.w.toFixed(1)}, ${(-TABLE.d).toFixed(1)}) + vec2(0.0, ${TABLE.z.toFixed(2)});
	vec3 sum = vec3(0.0);
	for (int i = 0; i < ${lamps}; i++) {
		vec2 d = max(abs(p - places[i].xy) - places[i].zw, 0.0);
		float q = dot(d, d) / 1.9;
		sum += colours[i] * (places[i].z + places[i].w) / (1.0 + q * q);
	}
	light = vec4(sum, 1.0);
}`;

const VERTEX = `in vec3 position;
in vec2 uv;
uniform mat4 modelViewMatrix;
uniform mat4 projectionMatrix;
out vec2 at;
void main() { at = uv; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }`;

const FRAGMENT = `precision highp float;
in vec2 at;
out vec4 paint;
uniform sampler2D shade;
uniform sampler2D spill;
uniform float force;
uniform float dark;
void main() {
	/* It hugs the console: how far this point is from its sides. */
	vec2 away = max(abs((at - 0.5) * vec2(${TABLE.w.toFixed(1)}, ${TABLE.d.toFixed(1)}) - vec2(0.0, ${TABLE.z.toFixed(2)})) - vec2(8.0, 7.0), 0.0);
	float near = exp(-length(away) * 1.2) * smoothstep(4.0, 1.0, length(away));
	vec3 light = texture(spill, at).rgb * force * near;
	light = light / (1.0 + max(light.r, max(light.g, light.b)));
	float a = texture(shade, at).a * dark;
	vec3 glow = pow(light, vec3(1.0 / 2.2)) * (1.0 - a);
	/* Never more colour than cover: a picture file could not keep it. */
	paint = vec4(glow, max(a, max(glow.r, max(glow.g, glow.b))));
}`;

/** The table at night: the shadow of the console, and the light of its lamps on the wood around it. */
export class Table {
	readonly mesh: Mesh;
	readonly #target = new WebGLRenderTarget(132, 124, { type: HalfFloatType, minFilter: LinearFilter, magFilter: LinearFilter, depthBuffer: false });
	readonly #scene = new Scene();
	readonly #camera = new OrthographicCamera(-1, 1, 1, -1, 0, 1);
	readonly #spread: RawShaderMaterial;
	readonly #paint: RawShaderMaterial;
	readonly #force = { value: 1 };
	readonly #dark = { value: 1 };
	readonly #quad = new PlaneGeometry(2, 2);

	constructor(shade: Texture, places: Vector4[], colours: Vector3[], ground: Object3D) {
		this.#spread = new RawShaderMaterial({ glslVersion: GLSL3, vertexShader: SPREAD, fragmentShader: spread(places.length), uniforms: { places: { value: places }, colours: { value: colours } }, depthTest: false });
		this.#scene.add(new Mesh(this.#quad, this.#spread));
		this.#paint = new RawShaderMaterial({
			glslVersion: GLSL3,
			vertexShader: VERTEX,
			fragmentShader: FRAGMENT,
			uniforms: { shade: { value: shade }, spill: { value: this.#target.texture }, force: this.#force, dark: this.#dark },
			transparent: true,
			depthWrite: false,
			blending: CustomBlending,
			blendSrc: OneFactor,
			blendDst: OneMinusSrcAlphaFactor
		});
		this.mesh = new Mesh(lay(new PlaneGeometry(TABLE.w, TABLE.d)), this.#paint);
		this.mesh.position.copy(ground.position);
		this.mesh.quaternion.copy(ground.quaternion);
		this.mesh.renderOrder = -1;
	}

	/** How strong the shadow and the light of the lamps are. */
	set(dark: number, force: number) {
		this.#dark.value = dark;
		this.#force.value = force;
	}

	/** After the lamps have changed. */
	update(renderer: WebGLRenderer) {
		renderer.setRenderTarget(this.#target);
		renderer.render(this.#scene, this.#camera);
		renderer.setRenderTarget(null);
	}

	dispose() {
		this.mesh.geometry.dispose();
		this.#quad.dispose();
		this.#paint.dispose();
		this.#spread.dispose();
		this.#target.dispose();
	}
}
