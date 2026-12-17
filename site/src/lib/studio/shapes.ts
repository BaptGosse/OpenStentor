import { BufferGeometry, ExtrudeGeometry, Float32BufferAttribute, Matrix4, Path, Shape, ShapeGeometry, Vector2, Vector3 } from 'three';

/** One unit of the scene is a hundred pixels of the drawing; its origin is the middle of the drawing. */
export const UNIT = 100;
export const VIEW = { x: 72, y: 0, w: 1658, h: 1456 };
const CX = VIEW.x + VIEW.w / 2;
const CY = VIEW.y + VIEW.h / 2;

export const toX = (x: number) => (x - CX) / UNIT;
export const toZ = (y: number) => (y - CY) / UNIT;
export const fromZ = (z: number) => z * UNIT + CY;

const point = (x: number, y: number) => new Vector2(toX(x), -toZ(y));
const FLAT = new Matrix4().makeRotationX(-Math.PI / 2);

/** Lays a shape drawn in the plane of the paper on the top of the console. */
export const lay = <T extends BufferGeometry>(geometry: T): T => geometry.applyMatrix4(FLAT);

/** Reads the subset of path data used by the drawing: M, H, V, L, C, A, Z and their relative forms. */
export function path<T extends Path>(data: string, into: T): T {
	const tokens = data.match(/[a-zA-Z]|-?\d*\.?\d+/g) ?? [];
	let i = 0;
	let x = 0;
	let y = 0;
	let command = '';
	const next = () => Number(tokens[i++]);
	const line = () => {
		const p = point(x, y);
		into.lineTo(p.x, p.y);
	};
	while (i < tokens.length) {
		if (/[a-zA-Z]/.test(tokens[i] ?? '')) command = tokens[i++] ?? '';
		const relative = command === command.toLowerCase();
		const bx = relative ? x : 0;
		const by = relative ? y : 0;
		switch (command.toUpperCase()) {
			case 'M': {
				x = bx + next();
				y = by + next();
				const p = point(x, y);
				into.moveTo(p.x, p.y);
				command = relative ? 'l' : 'L';
				break;
			}
			case 'L':
				x = bx + next();
				y = by + next();
				line();
				break;
			case 'H':
				x = bx + next();
				line();
				break;
			case 'V':
				y = by + next();
				line();
				break;
			case 'C': {
				const a = point(bx + next(), by + next());
				const b = point(bx + next(), by + next());
				x = bx + next();
				y = by + next();
				const p = point(x, y);
				into.bezierCurveTo(a.x, a.y, b.x, b.y, p.x, p.y);
				break;
			}
			case 'A': {
				const r = next();
				i += 3;
				const sweep = Number(tokens[i++]);
				const ex = bx + next();
				const ey = by + next();
				arc(into, x, y, ex, ey, r, sweep === 1);
				x = ex;
				y = ey;
				break;
			}
			default:
				into.closePath();
		}
	}
	return into;
}

function arc(into: Path, x0: number, y0: number, x1: number, y1: number, r: number, clockwise: boolean) {
	const half = Math.hypot(x1 - x0, y1 - y0) / 2;
	const reach = Math.sqrt(Math.max(0, r * r - half * half)) * (clockwise ? 1 : -1);
	const nx = -(y1 - y0) / (2 * half);
	const ny = (x1 - x0) / (2 * half);
	const cx = (x0 + x1) / 2 + nx * reach;
	const cy = (y0 + y1) / 2 + ny * reach;
	const from = Math.atan2(y0 - cy, x0 - cx);
	let to = Math.atan2(y1 - cy, x1 - cx);
	if (clockwise && to < from) to += Math.PI * 2;
	if (!clockwise && to > from) to -= Math.PI * 2;
	const steps = Math.max(10, Math.round(r / 2));
	for (let s = 1; s <= steps; s++) {
		const a = from + ((to - from) * s) / steps;
		const p = point(cx + r * Math.cos(a), cy + r * Math.sin(a));
		into.lineTo(p.x, p.y);
	}
}

const boxData = (x: number, y: number, w: number, h: number, r: number) =>
	`M${x + r} ${y}h${w - 2 * r}a${r} ${r} 0 0 1 ${r} ${r}v${h - 2 * r}a${r} ${r} 0 0 1 ${-r} ${r}h${-(w - 2 * r)}a${r} ${r} 0 0 1 ${-r} ${-r}v${-(h - 2 * r)}a${r} ${r} 0 0 1 ${r} ${-r}z`;

export const box = (x: number, y: number, w: number, h: number, r: number) => path(boxData(x, y, w, h, r), new Shape());
export const hole = (x: number, y: number, w: number, h: number, r: number) => path(boxData(x, y, w, h, r), new Path());

/** A solid that stands on `floor`, with a rounded upper edge. */
export function solid(shape: Shape, height: number, bevel: number, floor = 0, curve = 6): ExtrudeGeometry {
	const geometry = new ExtrudeGeometry(shape, {
		depth: height - bevel,
		bevelEnabled: bevel > 0,
		bevelThickness: bevel,
		bevelSize: bevel,
		bevelOffset: -bevel,
		bevelSegments: 4,
		curveSegments: curve
	});
	lay(geometry);
	geometry.translate(0, floor, 0);
	return geometry;
}

export function flat(shape: Shape | Shape[], height: number): ShapeGeometry {
	const geometry = lay(new ShapeGeometry(shape, 8));
	geometry.translate(0, height, 0);
	return geometry;
}

/** Texture coordinates seen from above, over a rectangle of the drawing. */
export function project(geometry: BufferGeometry, x: number, y: number, w: number, h: number): BufferGeometry {
	const position = geometry.getAttribute('position');
	const uv = new Float32Array(position.count * 2);
	for (let i = 0; i < position.count; i++) {
		uv[i * 2] = (position.getX(i) - toX(x)) / (w / UNIT);
		uv[i * 2 + 1] = 1 - (position.getZ(i) - toZ(y)) / (h / UNIT);
	}
	geometry.setAttribute('uv', new Float32BufferAttribute(uv, 2));
	return geometry;
}

/** A point of an outline, in the units of the drawing, and the direction that leaves it. */
export interface Edge {
	x: number;
	y: number;
	nx: number;
	ny: number;
}

/** Points of a quarter of a corner: enough for a close-up at twice the pixels. */
const CORNER = 32;

/**
 * A rectangle with round corners, always with the same number of points: two of them can be joined point by point.
 * The upper corners can be longer in one direction than in the other: quarters of an ellipse.
 */
export function rounded(left: number, top: number, right: number, foot: number, radius: number, upper: [w: number, h: number] = [radius, radius]): Edge[] {
	const corners: [number, number, number][] = [[left, top, 1], [right, top, 1.5], [right, foot, 0], [left, foot, 0.5]];
	return corners.flatMap(([x, y, quarter]) => {
		const [w, h] = y === top ? upper : [radius, radius];
		return Array.from({ length: CORNER + 1 }, (_, i) => {
			const turn = (quarter + i / CORNER / 2) * Math.PI;
			const [across, along] = [Math.cos(turn), Math.sin(turn)];
			const out = new Vector2(across / w, along / h).normalize();
			return { x: x + w * ((x === left ? 1 : -1) + across), y: y + h * ((y === top ? 1 : -1) + along), nx: out.x, ny: out.y };
		});
	});
}

/** A bend of a profile: a place on the drawing, its height above the face, and how far from it the bend begins. */
export type Bend = [x: number, y: number, lift: number, soft?: number];

const BEND = 4;
const ORIGIN = new Vector3();

/**
 * A skin through profiles that have the same bends, one for each point of an outline, from the foot to the top. Its normals
 * come from the directions of its lines and not from the size of its triangles, which are long where the outline is straight.
 */
export function loft(profiles: Bend[][]): BufferGeometry {
	const smooth = profiles.map((bends) =>
		bends.flatMap(([x, y, lift, soft = 0], i): [number, number, number][] => {
			const bend = new Vector3(x, y, lift);
			const ends = [bends[i - 1], bends[i + 1]].map((next) => {
				if (!next) return bend;
				const away = new Vector3(next[0], next[1], next[2]).sub(bend);
				return bend.clone().addScaledVector(away, Math.min(next[3] ? 0.5 : 0.9, soft / away.length()));
			});
			const [from = bend, to = bend] = ends;
			return Array.from({ length: soft ? BEND + 1 : 1 }, (_, k) => {
				const t = k / BEND;
				const p = soft ? from.clone().multiplyScalar((1 - t) ** 2).addScaledVector(bend, 2 * t * (1 - t)).addScaledVector(to, t * t) : bend;
				return [toX(p.x), p.z / UNIT, toZ(p.y)];
			});
		})
	);
	const rings = (smooth[0] ?? []).map((_, k) => smooth.map((profile) => new Vector3(...(profile[k] ?? [0, 0, 0]))));
	const geometry = skin(rings.map((ring) => ring.map((p): [number, number, number] => [p.x, p.y, p.z])));
	const normal = geometry.getAttribute('normal');
	const along = (before: Vector3 | undefined, p: Vector3, after: Vector3 | undefined) =>
		new Vector3().add(before ? p.clone().sub(before).normalize() : ORIGIN).add(after ? after.clone().sub(p).normalize() : ORIGIN);
	rings.forEach((ring, k) =>
		ring.forEach((p, i) => {
			const round = along(ring.at(i - 1), p, ring[(i + 1) % ring.length]);
			const found = round.cross(along(rings[k - 1]?.[i], p, rings[k + 1]?.[i])).normalize();
			const at = k * ring.length + i;
			const side = found.x * normal.getX(at) + found.y * normal.getY(at) + found.z * normal.getZ(at) < 0 ? -1 : 1;
			normal.setXYZ(at, found.x * side, found.y * side, found.z * side);
		})
	);
	return geometry;
}

/** Joins rings that have the same number of points into a closed skin. */
export function skin(rings: [number, number, number][][]): BufferGeometry {
	const count = rings[0]?.length ?? 0;
	const position: number[] = [];
	const index: number[] = [];
	for (const ring of rings) for (const p of ring) position.push(...p);
	for (let r = 0; r < rings.length - 1; r++) {
		for (let i = 0; i < count; i++) {
			const a = r * count + i;
			const b = r * count + ((i + 1) % count);
			index.push(a, b, a + count, b, b + count, a + count);
		}
	}
	const geometry = new BufferGeometry();
	geometry.setAttribute('position', new Float32BufferAttribute(position, 3));
	geometry.setIndex(index);
	geometry.computeVertexNormals();
	const normal = geometry.getAttribute('normal');
	const middle = Math.floor(rings.length / 4) * count;
	let outward = 0;
	for (let i = middle; i < middle + count; i++) outward += normal.getX(i) * (position[i * 3] ?? 0) + normal.getZ(i) * (position[i * 3 + 2] ?? 0);
	if (outward < 0) {
		for (let i = 0; i < index.length; i += 3) [index[i], index[i + 1]] = [index[i + 1] ?? 0, index[i] ?? 0];
		geometry.setIndex(index);
		geometry.computeVertexNormals();
	}
	return geometry;
}
