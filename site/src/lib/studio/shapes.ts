import { BufferGeometry, ExtrudeGeometry, Float32BufferAttribute, Matrix4, Path, Shape, ShapeGeometry, Vector2 } from 'three';

/** One unit of the scene is a hundred pixels of the drawing; its origin is the middle of the drawing. */
export const UNIT = 100;
export const VIEW = { x: 72, y: 0, w: 1658, h: 1456 };
const CX = VIEW.x + VIEW.w / 2;
const CY = VIEW.y + VIEW.h / 2;

export const toX = (x: number) => (x - CX) / UNIT;
export const toZ = (y: number) => (y - CY) / UNIT;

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
	for (let s = 1; s <= 10; s++) {
		const a = from + ((to - from) * s) / 10;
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
