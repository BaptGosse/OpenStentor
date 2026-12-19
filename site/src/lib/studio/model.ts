import {
	BackSide,
	BoxGeometry,
	CanvasTexture,
	Color,
	DoubleSide,
	Float32BufferAttribute,
	Group,
	InstancedMesh,
	LatheGeometry,
	LinearFilter,
	Matrix4,
	Mesh,
	MeshBasicMaterial,
	MeshStandardMaterial,
	Object3D,
	PlaneGeometry,
	RepeatWrapping,
	Scene,
	ShaderChunk,
	Shape,
	SRGBColorSpace,
	Vector2,
	Vector3,
	type BufferGeometry,
	type IUniform,
	type Texture,
	type WebGLProgramParametersWithUniforms
} from 'three';
import { FACE } from '#lib/desk.ts';
import { GLASS, grain, groundShadow, iconKey, keyLight, lettering, nameplate, recordLight, sheet } from './paint.ts';
import { createSound, type Sound } from './sound.ts';
import { TABLE } from './table.ts';
import { box, flat, fromZ, hole, lay, loft, path, project, rounded, skin, solid, toX, toZ, UNIT, type Bend, type Edge } from './shapes.ts';

export const centre = (index: number) => 297 + 164 * index;
export const padX = (index: number) => (index < 4 ? 1280 : 1467);
export const padY = (index: number) => 554 + 191 * (index % 4);
export const capY = (fader: number) => 1247 - 5.36 * fader;
export const KNOBS = [
	{ x: 1184, colour: '#ff5cf0', angle: -80 },
	{ x: 1321, colour: '#4bef5c', angle: 28 },
	{ x: 1459, colour: '#49b4ff', angle: -125 },
	{ x: 1597, colour: '#ffa24a', angle: 128 }
];
/**
 * The console is a wedge: its underside, its joint and the table go down towards its rear, `FALL` for each unit of depth.
 * Its face leans by 8.6 degrees towards the person when it stands on a table.
 */
const FALL = 0.152;
const FRONT = 1443;
const down = (front: number) => (y: number) => -front - (FRONT - y) * FALL;
const joint = down(70);
const underside = down(114);
export const table = down(122);

/** The slope of the display towards the person, in degrees from the face. */
export const TILT = 13.3;
/** Height of the frame of the display above the face: a thin lip in front, then the slope. */
const RISE = Math.tan((TILT * Math.PI) / 180);
export const lean = (y: number) => 15 + (512 - y) * RISE;
/** The glass, a hair lower than its frame. */
export const glassAt = (y: number) => lean(y) - 0.5;

/** A part that gives light: its material, and its place and size on the map of the light around it. */
export interface Lamp {
	material: MeshStandardMaterial;
	colour: Color;
	level: number;
	x: number;
	y: number;
	w: number;
	h: number;
	/** How strongly the part itself shines, and how much it lights what is around it. */
	shine: number;
	spill: number;
}

export interface Model {
	root: Group;
	shadow: Mesh;
	caps: Group[];
	picture: CanvasRenderingContext2D;
	pictureTexture: CanvasTexture;
	pictureScale: number;
	lamps: {
		display: Lamp;
		record: Lamp;
		keys: Lamp[];
		pads: Lamp[];
		listen: Lamp[];
		mute: Lamp[];
		rings: Lamp[];
		encoder: Lamp;
	};
	padParts: Mesh[];
	knobs: Group[];
	names: Mesh[];
	sound: Sound;
	lights: Lights;
	/** How the materials answer to the light: by day, or in the dark studio. */
	dress(night: boolean): void;
	dispose(): void;
}

type Finish = Partial<Pick<MeshStandardMaterial, 'roughness' | 'emissiveIntensity'>>;

/** What lights the surfaces besides the room. */
interface Lights {
	glow: IUniform<Texture | null>;
	edges: IUniform<number>;
	/** How much more light the white plastic gives back than the black one around it. */
	whites: IUniform<number>;
}

const canvasTexture = (canvas: HTMLCanvasElement, anisotropy: number) => {
	const texture = new CanvasTexture(canvas);
	texture.colorSpace = SRGBColorSpace;
	texture.anisotropy = anisotropy;
	return texture;
};

/** Whether an edge is wide enough on screen to be drawn: thinner than a pixel, a bright line would be dotted. */
const THICK = (bevel: number) => `float thick() { return smoothstep(0.7, 2.2, ${bevel.toFixed(3)} / max(length(fwidth(vPlace)), 0.00001)); }
float bend() { return 1.0; }
float edge(float up) { return exp(-pow((up - 0.8) / 0.13, 2.0)); }`;
/**
 * The same for a surface that has wide slopes: its edges are where it turns outwards, and wide enough where it does not turn at once.
 * The line spreads, and pales, as it nears the width of a pixel.
 */
const SLOPED = `float turning() { return length(fwidth(normalize(vFacing))); }
float thick() { return 1.0 - smoothstep(0.6, 1.6, turning()); }
float bend() {
	vec3 facing = normalize(vFacing);
	float outwards = dot(dFdx(facing), dFdx(vPlace)) + dot(dFdy(facing), dFdy(vPlace));
	return smoothstep(0.7, 2.0, outwards / max(dot(dFdx(vPlace), dFdx(vPlace)) + dot(dFdy(vPlace), dFdy(vPlace)), 0.0000001));
}
float edge(float up) {
	float wide = length(vec2(0.13, 0.6 * turning()));
	return max(exp(-pow((up - 0.8) / wide, 2.0)) * 0.13 / wide * bend(), 0.094 * smoothstep(0.0, 0.8, up));
}`;

/**
 * Lets a surface receive the light of the lamps around it, read from their map a little in front of it,
 * and moves the reflections of the soft boxes with the place, as they do close to an object. `contact` darkens
 * what is near the table, `fill` is the light that upright faces get back from the room. In the dark studio, `edges` is
 * the light that narrow strips behind the console and on its sides leave on every rounded edge, `bevel` wide: the slopes
 * of a `sloped` surface do not take it. `lamp` is how much of the lamp itself shows in it: on the glass it would hide the picture.
 */
function receive(material: MeshStandardMaterial, { glow, edges, whites }: Lights, strength: number, { contact = 0, fill = 0, bevel = 0.05, sloped = false, lamp = 1 } = {}): MeshStandardMaterial {
	material.onBeforeCompile = (shader: WebGLProgramParametersWithUniforms) => {
		shader.uniforms['glowMap'] = glow;
		shader.uniforms['edges'] = edges;
		if (fill) shader.uniforms['whites'] = whites;
		shader.vertexShader = shader.vertexShader
			.replace('#include <common>', '#include <common>\nvarying vec3 vPlace;\nvarying vec3 vFacing;')
			.replace(
				'#include <begin_vertex>',
				`#include <begin_vertex>
				vec4 place = vec4(position, 1.0);
				#ifdef USE_INSTANCING
				place = instanceMatrix * place;
				#endif
				vPlace = (modelMatrix * place).xyz;
				vFacing = mat3(modelMatrix) * normal;`
			);
		const reflections = ShaderChunk.envmap_physical_pars_fragment.replace(
			'envMapRotation * reflectVec',
			'envMapRotation * normalize(reflectVec + vPlace * 0.036)'
		);
		shader.fragmentShader = shader.fragmentShader
			.replace('#include <common>', `#include <common>\nuniform sampler2D glowMap;\nuniform float edges;${fill ? '\nuniform float whites;' : ''}\nvarying vec3 vPlace;\nvarying vec3 vFacing;\n${sloped ? SLOPED : THICK(bevel)}`)
			.replace('#include <envmap_physical_pars_fragment>', reflections)
			.replace(
				'#include <emissivemap_fragment>',
				`#include <emissivemap_fragment>
				{
					vec3 facing = normalize(vFacing);
					float drawn = thick();
					vec2 at = (vPlace.xz + facing.xz * 0.28) / vec2(${(1658 / UNIT).toFixed(3)}, ${(1456 / UNIT).toFixed(3)}) + 0.5;
					float near = exp(-max(vPlace.y, 0.0) * 1.1) * smoothstep(-1.2, 0.0, vPlace.y);
					float side = 0.55 + 0.75 * length(facing.xz);
					totalEmissiveRadiance += (diffuseColor.rgb + 0.045) * texture2D(glowMap, at).rgb * near * side * ${strength.toFixed(2)};
					float round = mix(0.094, edge(facing.y), drawn);
					float strips = 0.3 + 0.45 * max(-facing.z, 0.0) + 0.5 * abs(facing.x);
					totalEmissiveRadiance += vec3(0.94, 0.95, 1.0) * round * strips * edges;
				}`
			)
			.replace(
				'#include <aomap_fragment>',
				`#include <aomap_fragment>
				{
					float shade = mix(1.0, smoothstep(-0.25, 0.75, vPlace.y), ${contact.toFixed(2)} * (1.0 - 0.7 * max(normalize(vFacing).y, 0.0)));
					reflectedLight.indirectDiffuse *= shade * (1.0 + ${fill.toFixed(2)} * (1.0 - max(normalize(vFacing).y, 0.0)));
					reflectedLight.indirectSpecular *= shade;
					reflectedLight.directSpecular *= ${lamp.toFixed(1)};
					float drawn = thick();
					if (edges > 0.0 && normalize(vFacing).y > 0.05 && normalize(vFacing).y < 0.99) {
						float turned = drawn * mix(0.2, 1.0, bend());
						reflectedLight.indirectSpecular *= turned;
						reflectedLight.directSpecular *= turned;
					}${fill ? '\n\t\t\t\t\treflectedLight.indirectDiffuse *= whites;\n\t\t\t\t\treflectedLight.directDiffuse *= 1.0 + (whites - 1.0) * 0.6;' : ''}
				}`
			);
	};
	material.customProgramCacheKey = () => `receive-${strength}-${contact}-${fill}-${bevel}-${sloped}-${lamp}`;
	return material;
}

/** Silicone lit from below: the light gathers on the edges, and whitens where it is strongest. */
function lit(material: MeshStandardMaterial, keep: <T extends { dispose(): void }>(item: T) => T): MeshStandardMaterial {
	const before = material.onBeforeCompile;
	material.onBeforeCompile = (shader, renderer) => {
		before.call(material, shader, renderer);
		shader.fragmentShader = shader.fragmentShader.replace(
			'#include <emissivemap_fragment>',
			`#include <emissivemap_fragment>
			{
				float power = max(emissive.r, max(emissive.g, emissive.b));
				float rim = pow(1.0 - clamp(dot(normalize(vViewPosition), normal), 0.0, 1.0), 2.0);
				totalEmissiveRadiance *= 1.0 + 0.35 * rim;
				totalEmissiveRadiance += vec3(0.07) * smoothstep(0.95, 1.5, power) * power;
			}`
		);
	};
	material.customProgramCacheKey = () => 'lit';
	return keep(material);
}

/**
 * The edge of the face, the same all around; the slope behind it, 8 units wide on the sides and in front, 58 at the rear;
 * the walls, the joint and the tray under it. The slope has corners of its own, longer than those of the face.
 */
function bodySkin(): { shell: BufferGeometry; gap: BufferGeometry; top: Shape } {
	const inside = 12;
	const edge = rounded(95, 78, 1706, 1435, 70);
	const widest = rounded(87, 20, 1714, 1443, 78, [89, 98]);
	const places = edge.map((face, i) => {
		const belt = widest[i] ?? face;
		const at = ({ x, y, nx, ny }: Edge, out: number, lift: number, soft = 0): Bend => [x + nx * out, y + ny * out, lift, soft];
		const [rear, front] = [Math.max(0, -belt.ny) ** 2, Math.max(0, belt.ny) ** 2];
		const low = -50 + 14 * rear ** 0.6;
		const line = joint(belt.y);
		const wall = (line - low) * (0.096 - 0.066 * rear);
		return { face, belt, at, low, line, wall, tray: wall + 2 * front };
	});
	const shell = loft(
		places.map(({ face, belt, at, low, line, wall, tray }) => [
			at(belt, -78, underside(belt.y)),
			at(belt, tray - 2, underside(belt.y), 18),
			at(belt, tray, line - 2.5, 2.5),
			at(belt, tray - 8, line - 2.5),
			at(belt, wall - 8, line + 2.5),
			at(belt, wall, line + 2.5, 2.5),
			at(belt, 0, low, 6),
			at(face, 1.2, -11, 2),
			at(face, 0, -2, 9),
			at(face, -inside, -2)
		])
	);
	const gap = loft(places.map(({ belt, at, line, wall }) => [at(belt, wall - 5, line - 4), at(belt, wall - 5, line + 4)]));
	const top = new Shape(edge.map(({ x, y, nx, ny }) => new Vector2(toX(x - nx * inside), -toZ(y - ny * inside))));
	return { shell, gap, top };
}

/** The wedge that holds the display: its back and its sides lean in, and its frame follows the glass. */
function housing(): BufferGeometry {
	const [foot, frame, glass] = [rounded(337, 88, 1076, 519, 26), rounded(350, 122, 1063, 512, 14), rounded(GLASS.x, GLASS.y, GLASS.x + GLASS.w, GLASS.y + GLASS.h, 5)];
	return loft(
		foot.map(({ x, y, ny }, i) => {
			const [rim, hole] = [frame[i] ?? { x, y }, glass[i] ?? { x, y }];
			return [
				[x, y, -2],
				[rim.x, rim.y, lean(rim.y), 5 + 4 * Math.max(0, ny) ** 2],
				[hole.x, hole.y, lean(hole.y)]
			];
		})
	);
}

/** Lays what is drawn on the face on the slope of the glass. */
function slope(geometry: BufferGeometry): BufferGeometry {
	const position = geometry.getAttribute('position');
	for (let i = 0; i < position.count; i++) position.setY(i, glassAt(fromZ(position.getZ(i))) / UNIT);
	geometry.computeVertexNormals();
	return geometry;
}

/** Half width, half length, height and rounding of a cap, in the units of the drawing. */
const CAP = { w: 29, l: 60, h: 60, edge: 4.5, bow: 7, corner: 6, draft: 1.4 };
/** The marks of a cap: how far they run from its middle, over the top then down its side, and half their width. */
const MARK = { from: 11, to: 60, half: 2.5 };

/** The finger rest: a shallow curve along the cap, open on both sides, with a soft crease before each raised end. */
function saddle(x: number, y: number): number {
	const crease = 41 - 11 * (x / CAP.w) ** 2;
	const soft = 0.05;
	return 8.5 * soft * Math.log1p(Math.exp((1 - (y / crease) ** 2) / soft));
}

/** The outline of a cap, inset: straight sides, ends bowed outwards, rounded upright edges. */
function capOutline(inset: number, coarse: number): [number, number][] {
	const w = Math.max(0, CAP.w - inset);
	const r = Math.min(Math.max(0, CAP.corner - inset), w * 0.8);
	const end = (x: number) => CAP.l - inset - CAP.bow * (x / CAP.w) ** 2;
	const normal = (x: number) => {
		const slope = (2 * CAP.bow * x) / CAP.w ** 2;
		return new Vector2(slope, 1).normalize();
	};
	let [near, far] = [0, w];
	for (let k = 0; k < 40; k++) {
		const x = (near + far) / 2;
		if (x - r * normal(x).x > w - r) far = x;
		else near = x;
	}
	const n = normal(near);
	const turn = Math.atan2(n.y, n.x);
	const centre = end(near) - r * n.y;
	const quarter: [number, number][] = [];
	const [side, round, bow] = [60 / coarse, 12 / coarse, 20 / coarse];
	for (let k = 0; k <= side; k++) quarter.push([w, (centre * k) / side]);
	for (let k = 1; k <= round; k++) quarter.push([w - r + r * Math.cos((turn * k) / round), centre + r * Math.sin((turn * k) / round)]);
	for (let k = 1; k <= bow; k++) quarter.push([near * (1 - k / bow), end(near * (1 - k / bow))]);
	const back = quarter.slice(0, -1).reverse();
	const half = [...quarter, ...back.map(([x, y]): [number, number] => [-x, y])];
	return [...half, ...half.slice(1, -1).reverse().map(([x, y]): [number, number] => [x, -y])];
}

/** A tall cap: the curve of the finger rest along its length, carried across its width, with rounded edges. */
function capGeometry(coarse: number): BufferGeometry {
	const { edge } = CAP;
	const rings: [number, number, number][][] = [];
	const along: number[] = [];
	const ring = (inset: number, height: (top: number) => number, path: (x: number, y: number, z: number) => number) =>
		rings.push(
			capOutline(inset, coarse).map(([x, y]) => {
				const z = height(CAP.h - saddle(Math.min(CAP.w, Math.max(-CAP.w, x)), y));
				along.push(Math.sign(x) * path(Math.abs(x), y, z));
				return [x / UNIT, z / UNIT, y / UNIT];
			})
		);
	const turned = CAP.w - edge + (edge * Math.PI) / 2;
	for (const t of [0, 0.02, 0.06, 0.25, 0.5, 0.75, 0.94, 0.985]) {
		const height = (top: number) => 3 + (top - edge - 3) * t;
		ring(t === 0 ? 0.6 - CAP.draft : -CAP.draft * (1 - t), height, (_, y, z) => turned + (CAP.h - saddle(CAP.w, y) - edge - z));
	}
	for (let k = 0; k <= 10; k++) {
		const a = (k / 10) * (Math.PI / 2);
		ring(edge * (1 - Math.cos(a)), (top) => top - edge * (1 - Math.sin(a)), () => turned - edge * a);
	}
	const first = rings.length;
	for (let d = edge + 0.75; d < CAP.w; d += 0.75 * coarse) ring(d, (top) => top, (x) => x);
	ring(CAP.w, (top) => top, (x) => x);
	const geometry = skin(rings);
	const position = geometry.getAttribute('position');
	const normal = geometry.getAttribute('normal');
	const unrolled = new Float32Array(position.count * 2);
	const size = rings[0]?.length ?? 0;
	for (let i = 0; i < position.count; i++) {
		const [x, y] = [position.getX(i) * UNIT, position.getZ(i) * UNIT];
		unrolled.set([along[i] ?? 0, y], i * 2);
		if (i < first * size) continue;
		const slope = new Vector3(saddle(x + 0.5, y) - saddle(x - 0.5, y), 1, saddle(x, y + 0.5) - saddle(x, y - 0.5)).normalize();
		normal.setXYZ(i, slope.x, slope.y, slope.z);
	}
	geometry.setAttribute('unrolled', new Float32BufferAttribute(unrolled, 2));
	return geometry;
}

/** Draws the two marks in the plastic itself, so that they stay sharp at any distance. */
function marked(material: MeshStandardMaterial): MeshStandardMaterial {
	const before = material.onBeforeCompile;
	const { from, to, half } = MARK;
	material.onBeforeCompile = (shader, renderer) => {
		before.call(material, shader, renderer);
		shader.vertexShader = `attribute vec2 unrolled;\nvarying vec2 vUnrolled;\n${shader.vertexShader}`.replace('#include <begin_vertex>', '#include <begin_vertex>\nvUnrolled = unrolled;');
		shader.fragmentShader = `varying vec2 vUnrolled;\n${shader.fragmentShader}`.replace(
			'#include <color_fragment>',
			`#include <color_fragment>
			{
				float run = abs(vUnrolled.x);
				float away = length(vec2(run - clamp(run, ${(from + half).toFixed(1)}, ${(to - half).toFixed(1)}), vUnrolled.y)) - ${half.toFixed(1)};
				diffuseColor.rgb = mix(vec3(0.004), diffuseColor.rgb, smoothstep(-0.5, 0.5, away / max(fwidth(vUnrolled.y) + fwidth(run) * 0.5, 0.0001)));
			}`
		);
	};
	material.customProgramCacheKey = () => 'marked';
	return material;
}

const lathe = (profile: [number, number][], segments = 72) => new LatheGeometry(profile.map(([r, y]) => new Vector2(r / UNIT, y)), segments);

function knobGeometry(r: number, height: number): BufferGeometry {
	const b = 5;
	const profile: [number, number][] = [[r + 1.5, 0], [r, 0.06]];
	for (let k = 0; k <= 6; k++) {
		const a = (k / 6) * (Math.PI / 2);
		profile.push([r - b + b * Math.cos(a), height - b / UNIT + (b / UNIT) * Math.sin(a)]);
	}
	profile.push([r * 0.72, height - 0.012], [r * 0.68, height - 0.03], [0.001, height - 0.035]);
	return lathe(profile);
}

const ringGeometry = (inner: number, outer: number, height: number) =>
	lathe([[outer, 0], [outer, height * 0.55], [outer - 1.2, height * 0.9], [outer - 3, height], [inner + 3, height], [inner + 1, height * 0.85], [inner, height * 0.5], [inner, 0]], 96);

/** Builds the console. `pause` is awaited between its parts. */
export async function createModel(anisotropy: number, labels: string[], light: boolean, pause: () => Promise<void>): Promise<Model> {
	const root = new Group();
	const lights: Lights = { glow: { value: null }, edges: { value: 0 }, whites: { value: 1 } };
	const disposables: { dispose(): void }[] = [];
	const keep = <T extends { dispose(): void }>(item: T): T => {
		disposables.push(item);
		return item;
	};

	const metal = new MeshStandardMaterial({ color: '#181818', roughness: 0.4 });
	if (!light) {
		const noise = keep(new CanvasTexture(grain()));
		noise.wrapS = noise.wrapT = RepeatWrapping;
		noise.repeat.set(0.55, 0.55);
		noise.anisotropy = anisotropy;
		metal.bumpMap = noise;
		metal.bumpScale = 0.5;
	}
	const paint = keep(receive(metal, lights, 4.5, { bevel: 0.018 }));
	const casing = keep(receive(new MeshStandardMaterial({ color: '#181818', roughness: 0.4 }), lights, 1.1, { sloped: true }));
	const shell = keep(receive(new MeshStandardMaterial({ color: '#131313', roughness: 0.34 }), lights, 2, { sloped: true }));
	const black = keep(receive(new MeshStandardMaterial({ color: '#0b0b0b', roughness: 0.4 }), lights, 4));
	const rubber = keep(receive(new MeshStandardMaterial({ color: '#101010', roughness: 0.42 }), lights, 1.5, { contact: 0.6 }));
	const pit = keep(new MeshBasicMaterial({ color: '#050505' }));
	const ink = keep(receive(new MeshStandardMaterial({ color: '#f2f2f2', roughness: 0.7, emissive: '#ffffff', emissiveIntensity: 0.12 }), lights, 0.25));

	const add = (geometry: BufferGeometry, material: MeshStandardMaterial | MeshBasicMaterial, parent: Object3D = root, shadow = false) => {
		const mesh = new Mesh(keep(geometry), material);
		mesh.castShadow = shadow;
		mesh.receiveShadow = !(material instanceof MeshBasicMaterial);
		parent.add(mesh);
		return mesh;
	};

	/* Body, and the plate with its slots */
	const body = bodySkin();
	add(body.shell, shell);
	add(body.gap, pit);
	const slots = Array.from({ length: 6 }, (_, i) => hole(centre(i) - 9, 683, 18, 594, 9));
	body.top.holes.push(...slots);
	add(flat(body.top, -0.02), shell);
	const face = path(FACE, new Shape());
	face.holes.push(...Array.from({ length: 6 }, (_, i) => hole(centre(i) - 7, 685, 14, 590, 7)));
	const plate = solid(face, 0.3, 0.018, -0.3, 10);
	const uv = plate.getAttribute('uv');
	const position = plate.getAttribute('position');
	for (let i = 0; i < position.count; i++) uv.setXY(i, position.getX(i), position.getZ(i));
	add(plate, paint);
	for (let i = 0; i < 6; i++) {
		add(flat(box(centre(i) - 14, 678, 28, 604, 12), -0.31), pit);
		add(solid(box(centre(i) - 2.5, 690, 5, 580, 1), 0.22, 0.01, -0.3), shell);
	}

	await pause();

	/* Printed lines */
	const PRINT = 0.003;
	const lines: Shape[] = [];
	for (let i = 0; i < 6; i++) {
		const x = centre(i);
		lines.push(box(x - 82.25, 562, 2.5, 823, 0.5));
		for (let mark = 0; mark < 11; mark++) {
			const y = 711 + 53.6 * mark;
			if (mark === 3) lines.push(box(x - 54, y - 4, 26, 8, 2));
			else if (mark === 0 || mark === 10) lines.push(box(x - 46, y - 4, 17, 8, 2.5));
			else lines.push(box(x - 46, y - 1.25, 17, 2.5, 0.5));
		}
	}
	const frame = box(1257.5, 533.5, 373, 869, 15.5);
	frame.holes.push(hole(1260.5, 536.5, 367, 863, 12.5));
	lines.push(frame, box(1349.75, 1275, 2.5, 18, 0.5), box(1547.75, 1275, 2.5, 18, 0.5), box(1358, 1298.75, 183, 2.5, 0.5));
	lines.push(box(1444.75, 1300, 2.5, 55, 0.5), box(1401, 1353.75, 88, 2.5, 0.5), box(1095, 399.5, 92, 3, 0.5));
	add(flat(lines, PRINT), ink);
	const corner = (flip: boolean) => {
		const s = new Shape();
		const x = flip ? 1541 : 1359;
		const d = flip ? 1 : -1;
		path(`M${x} 1301.250C${x + d * 5} 1301.250 ${x + d * 9.25} 1297 ${x + d * 9.25} 1292L${x + d * 6.75} 1292C${x + d * 6.75} 1296 ${x + d * 4} 1298.750 ${x} 1298.750Z`, s);
		return s;
	};
	add(flat([corner(false), corner(true)], PRINT), ink);
	const tick = keep(flat(box(901 - 2, 728 - 5.75, 4, 11.5, 0.5), PRINT));
	const ticks = new InstancedMesh(tick, ink, 32);
	const placed = new Matrix4();
	const turn = new Matrix4();
	KNOBS.forEach((knob, k) => {
		[0, 30, 90, 150, 180, 210, 270, 330].forEach((degrees, i) => {
			if (degrees === 0 || degrees === 180) placed.makeScale(0, 0, 0);
			else {
				const a = (degrees * Math.PI) / 180;
				turn.makeRotationY(-a);
				placed.makeTranslation(toX(knob.x) + Math.sin(a) * 0.615, 0, toZ(223) - Math.cos(a) * 0.615).multiply(turn);
			}
			ticks.setMatrixAt(k * 8 + i, placed);
		});
	});
	root.add(ticks);
	for (const area of lettering(light ? 3 : 4)) {
		const texture = keep(canvasTexture(area.canvas, anisotropy));
		const mesh = add(lay(new PlaneGeometry(area.w / UNIT, area.h / UNIT)), keep(new MeshBasicMaterial({ map: texture, transparent: true, depthWrite: false, toneMapped: false })));
		mesh.position.set(toX(area.x + area.w / 2), PRINT, toZ(area.y + area.h / 2));
	}

	const names = labels.map((label, i) => {
		const c = nameplate(label);
		const material = keep(new MeshBasicMaterial({ map: keep(canvasTexture(c, anisotropy)), transparent: true, opacity: 0, depthWrite: false, toneMapped: false }));
		const mesh = add(lay(new PlaneGeometry(1.6, 0.4)), material);
		mesh.position.set(toX(centre(i)), PRINT, toZ(657));
		return mesh;
	});

	await pause();

	/* Display */
	add(housing(), casing, root, true);
	const pictureScale = light ? 1.6 : 2.2;
	const picture = sheet(Math.round(GLASS.w * pictureScale), Math.round(GLASS.h * pictureScale));
	const pictureTexture = keep(canvasTexture(picture.canvas, anisotropy));
	pictureTexture.generateMipmaps = true;
	const glass = keep(receive(new MeshStandardMaterial({ color: '#000000', roughness: 0.1, envMapIntensity: 0.14, emissive: '#ffffff', emissiveMap: pictureTexture }), lights, 0, { sloped: true, lamp: 0 }));
	add(project(slope(flat(box(GLASS.x - 2, GLASS.y - 2, GLASS.w + 4, GLASS.h + 4, 5), 0)), GLASS.x, GLASS.y, GLASS.w, GLASS.h), glass);

	await pause();

	/* Lamps */
	const keyMap = keep(canvasTexture(keyLight(false), anisotropy));
	const padMap = keep(canvasTexture(keyLight(true), anisotropy));
	const lamp = (material: MeshStandardMaterial, x: number, y: number, w: number, h: number, shine: number, spill: number): Lamp => ({ material, colour: new Color('#fff'), level: 1, x, y, w, h, shine, spill });
	const silicone = (map: Texture) =>
		lit(receive(new MeshStandardMaterial({ color: '#1c1c1c', roughness: 0.36, emissiveMap: map, emissive: '#fff' }), lights, 0.2), keep);
	const key = (x: number, y: number, w: number, h: number, height: number, map: Texture, shine: number, spill: number) => {
		add(flat(box(x - 3, y - 3, w + 6, h + 6, 7), 0.002), pit);
		const material = silicone(map);
		const mesh = add(project(solid(box(x, y, w, h, 6), height, 0.03), x, y, w, h), material, root, true);
		return { mesh, lamp: lamp(material, x + w / 2, y + h / 2, w, h, shine, spill) };
	};
	const keys = Array.from({ length: 6 }, (_, i) => key(centre(i) - 34, 562, 68, 68, 0.13, keyMap, 0.96, 1));
	const pads = Array.from({ length: 8 }, (_, i) => key(padX(i), padY(i), 142, 142, 0.17, padMap, 0.96, 1.1));
	const listenMap = keep(canvasTexture(iconKey('listen'), anisotropy));
	const muteMap = keep(canvasTexture(iconKey('mute'), anisotropy));
	const listen = Array.from({ length: 6 }, (_, i) => key(centre(i) - 61, 1331.5, 52, 51, 0.11, listenMap, 1, 0.4));
	const mute = Array.from({ length: 6 }, (_, i) => key(centre(i) + 11, 1331.5, 52, 51, 0.11, muteMap, 1, 0.4));
	for (const [icon, x] of [['previous', 1307], ['next', 1495]] as const) {
		const bank = key(x, 1331, 88, 51, 0.12, keep(canvasTexture(iconKey(icon), anisotropy)), 0, 0);
		bank.lamp.material.map = bank.lamp.material.emissiveMap;
		bank.lamp.material.emissiveMap = null;
		bank.lamp.material.emissive.set('#000');
		bank.lamp.material.color.set('#e6e6e6');
	}

	await pause();

	const put = (geometry: BufferGeometry, material: MeshStandardMaterial | MeshBasicMaterial, x: number, y: number, shadow = false, parent: Object3D = root) => {
		const mesh = add(geometry, material, parent, shadow);
		mesh.position.set(toX(x), 0, toZ(y));
		return mesh;
	};
	put(lathe([[58, 0], [57, 0.07], [54, 0.09], [51, 0.06], [50, 0]]), black, 216, 402);
	const recordMap = keep(canvasTexture(recordLight(), anisotropy));
	const recordMaterial = silicone(recordMap);
	const dome = lathe([[50, 0], [50, 0.1], [48.5, 0.13], [45, 0.15], [30, 0.165], [0.001, 0.17]]);
	dome.translate(toX(216), 0, toZ(402));
	project(dome, 166, 352, 100, 100);
	add(dome, recordMaterial, root, true);

	const rings: Lamp[] = [];
	const knobs: Group[] = [];
	const ringOf = (inner: number, outer: number, x: number, y: number, height: number) => {
		put(lathe([[outer + 2, 0.004], [inner - 2, 0.004]]), pit, x, y).rotation.y = 0;
		const material = keep(receive(new MeshStandardMaterial({ color: '#2a2a2a', roughness: 0.45, emissive: '#fff' }), lights, 0.2));
		put(ringGeometry(inner, outer, height), material, x, y);
		return lamp(material, x, y, outer * 1.7, outer * 1.7, 1.1, 0.55);
	};
	const pointerGeometry = keep(solid(box(901 - 1.9, 728 - 35, 3.8, 17, 1.5), 0.012, 0, 0.665));
	const knob = keep(knobGeometry(39, 0.7));
	for (const k of KNOBS) {
		rings.push(ringOf(40.5, 49.5, k.x, 223, 0.09));
		const cap = new Group();
		cap.position.set(toX(k.x), 0, toZ(223));
		const turned = new Mesh(knob, rubber);
		turned.castShadow = turned.receiveShadow = true;
		cap.add(turned, new Mesh(pointerGeometry, ink));
		root.add(cap);
		knobs.push(cap);
	}
	const encoder = ringOf(54, 67, 1253, 400, 0.12);
	encoder.colour.set('#ffffff');
	encoder.spill = 0.22;
	put(knobGeometry(52, 0.66), rubber, 1253, 400, true);

	await pause();

	/* Caps */
	const capShape = keep(capGeometry(light ? 2 : 1));
	const capMaterial = keep(marked(receive(new MeshStandardMaterial({ color: '#d4d4d6', roughness: 0.36 }), lights, 0.8, { contact: 0.3, fill: 1.5 })));
	const stem = keep(new BoxGeometry(0.07, 0.36, 0.34));
	const steel = keep(new MeshStandardMaterial({ color: '#6a6a6a', metalness: 1, roughness: 0.35 }));
	const contact = sheet(128, 192);
	contact.filter = 'blur(11px)';
	contact.fillStyle = 'rgba(0,0,0,1)';
	contact.beginPath();
	contact.roundRect(34, 36, 60, 122, 14);
	contact.fill();
	const contactTexture = keep(canvasTexture(contact.canvas, 1));
	const contactMaterial = keep(new MeshBasicMaterial({ map: contactTexture, transparent: true, depthWrite: false, toneMapped: false }));
	const contactPlane = keep(lay(new PlaneGeometry(1.16, 1.74)));
	const caps = Array.from({ length: 6 }, (_, i) => {
		const cap = new Group();
		const top = new Mesh(capShape, capMaterial);
		top.castShadow = top.receiveShadow = true;
		const under = new Mesh(contactPlane, contactMaterial);
		under.position.y = 0.006;
		under.renderOrder = 1;
		const shaft = new Mesh(stem, steel);
		cap.add(top, under, shaft);
		cap.position.x = toX(centre(i));
		root.add(cap);
		return cap;
	});

	/* Black paint takes the light of the lamps in a smaller, harder patch at night: its edges are drawn by it. */
	const finishes = ([
		[paint, { roughness: 0.36 }],
		[casing, { roughness: 0.26 }],
		[shell, { roughness: 0.26 }],
		[black, { roughness: 0.3 }],
		[rubber, { roughness: 0.34 }],
		[ink, { emissiveIntensity: 0.5 }]
	] as [MeshStandardMaterial, Finish][]).map(([material, dark]) => {
		const day = Object.fromEntries((Object.keys(dark) as (keyof Finish)[]).map((name) => [name, material[name]])) as Finish;
		return [material, day, dark] as const;
	});

	await pause();
	const sound = createSound(keep);
	root.add(sound.object);

	const shade = keep(canvasTexture(groundShadow(), 1));
	shade.minFilter = LinearFilter;
	const shadow = new Mesh(keep(lay(new PlaneGeometry(TABLE.w, TABLE.d))), keep(new MeshBasicMaterial({ map: shade, transparent: true, depthWrite: false, toneMapped: false })));
	shadow.position.set(0, table(fromZ(TABLE.z)) / UNIT, TABLE.z);
	shadow.rotation.x = -Math.atan(FALL);
	shadow.renderOrder = -1;
	root.add(shadow);

	return {
		root,
		shadow,
		caps,
		picture,
		pictureTexture,
		pictureScale,
		lamps: {
			display: lamp(glass, 707, 370, 560, 250, 1, 0.1),
			record: lamp(recordMaterial, 216, 402, 84, 84, 0.94, 0.9),
			keys: keys.map((k) => k.lamp),
			pads: pads.map((p) => p.lamp),
			listen: listen.map((k) => k.lamp),
			mute: mute.map((k) => k.lamp),
			rings,
			encoder
		},
		padParts: pads.map((p) => p.mesh),
		knobs,
		names,
		sound,
		lights,
		dress(night) {
			for (const [material, day, dark] of finishes) Object.assign(material, night ? dark : day);
		},
		dispose: () => disposables.forEach((d) => d.dispose())
	};
}

type Triple = [number, number, number];
/** A soft box: its size, its power, where it hangs and what it looks at. */
type Panel = [w: number, h: number, power: number, at: Triple, target?: Triple];

interface Room {
	walls: Triple;
	panels: Panel[];
}

/** By day, large soft boxes over the table, brighter in their middle, and the light that the table gives back. */
const DAY: Room = {
	walls: [0.11, 0.11, 0.115],
	panels: [
		[30, 18, 7, [-4, 21, -9]],
		[22, 13, 4.2, [-15, 12, -24]],
		[8, 24, 3.4, [-28, 8, 3]],
		[6, 22, 3.4, [29, 8, -8]],
		[16, 12, 3.6, [24, 13, 17]],
		[34, 12, 3, [4, 13, 27]],
		[60, 5, 1.2, [0, 1.5, -31]],
		[26, 4, 1.6, [-8, 1, 30]],
		[68, 68, 0.4, [0, -8, 0]]
	]
};

/**
 * At night, a black object in a dark studio: low narrow strips, behind it and along its sides, draw its edges, and a weak box
 * overhead gives its top a slope of light.
 */
const NIGHT: Room = {
	walls: [0.02, 0.02, 0.023],
	panels: [
		[64, 1.4, 12, [0, 2, -32]],
		[54, 1.6, 12, [-33, 3, -6]],
		[54, 1.6, 12, [33, 3, -6]],
		[26, 10, 1, [-8, 24, -10]],
		[34, 2, 3, [0, 9, 32]]
	]
};

/** The room around the console, with its soft boxes. */
export function createRoom(night = false): { scene: Scene; dispose(): void } {
	const { walls: [red, green, blue], panels } = night ? NIGHT : DAY;
	const scene = new Scene();
	const items: { dispose(): void }[] = [];
	const soft = sheet(256, 256);
	const fade = soft.createRadialGradient(128, 128, 20, 128, 128, 150);
	fade.addColorStop(0, '#fff');
	fade.addColorStop(0.6, '#9a9a9a');
	fade.addColorStop(1, '#161616');
	soft.fillStyle = fade;
	soft.fillRect(0, 0, 256, 256);
	const map = new CanvasTexture(soft.canvas);
	items.push(map);
	const walls = new MeshBasicMaterial({ color: new Color().setRGB(red, green, blue), side: BackSide });
	const room = new BoxGeometry(70, 50, 70);
	scene.add(new Mesh(room, walls));
	items.push(walls, room);
	for (const [w, h, power, at, [x, y, z] = [0, 0, 0]] of panels) {
		const material = new MeshBasicMaterial({ color: new Color(power, power, power), map, side: DoubleSide });
		const geometry = new PlaneGeometry(w, h);
		const mesh = new Mesh(geometry, material);
		mesh.position.set(...at);
		mesh.lookAt(x, y, z);
		scene.add(mesh);
		items.push(material, geometry);
	}
	return { scene, dispose: () => items.forEach((i) => i.dispose()) };
}
