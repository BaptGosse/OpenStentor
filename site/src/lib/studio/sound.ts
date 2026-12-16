import { CapsuleGeometry, Color, InstancedBufferAttribute, InstancedMesh, MeshBasicMaterial, Object3D, Vector3 } from 'three';
import { COLOURS } from './colours.ts';
import { toX, toZ } from './shapes.ts';

type Keep = <T extends { dispose(): void }>(item: T) => T;

/** What brings the voice to the console. */
export interface Sound {
	object: Object3D;
	/** `sound` is how far it has come, from 0 to 1; `from` is the far end of the line, seen from the key, and `loud` how much larger it is. */
	move(sound: number, time: number, from: { x: number; y: number; z: number; loud: number }): void;
}

const BARS = 64;

/** The level line of a voice: it comes from the left, bends, and goes down into the key of the first channel. */
export function createSound(keep: Keep): Sound {
	const bar = keep(new CapsuleGeometry(1, 0.002, 10, 20));
	const stretch = new InstancedBufferAttribute(new Float32Array(BARS), 1);
	bar.setAttribute('stretch', stretch);
	const paint = keep(new MeshBasicMaterial({ toneMapped: false }));
	paint.onBeforeCompile = (shader) => {
		shader.vertexShader = `attribute float stretch;\n${shader.vertexShader}`.replace('#include <begin_vertex>', '#include <begin_vertex>\ntransformed.y += sign(position.y) * stretch;');
	};
	const object = new InstancedMesh(bar, paint, BARS);
	object.frustumCulled = false;
	const hues = COLOURS.map((c) => new Color(c));
	const part = new Object3D();
	const colour = new Color();
	const key = new Vector3(toX(297), 0.12, toZ(596));
	return {
		object,
		move(sound, time, from) {
			object.visible = sound > 0.002;
			if (!object.visible) return;
			const flow = time * 0.9;
			const reach = (from.x ** 2 + from.y ** 2 + from.z ** 2) / 271.56;
			for (let i = 0; i < BARS; i++) {
				const step = (i + (flow % 1)) / BARS;
				const to = step;
				const near = 1 - to;
				const bend = Math.max(0, 1 - near / 0.16);
				part.position.set(key.x + near * from.x, key.y + (0.55 + from.y * near) * (1 - bend ** 2.4), key.z + near * from.z);
				const number = i - Math.floor(flow);
				const wave = 0.5 + 0.5 * Math.sin(number * 1.7);
				const voice = 0.35 + 0.65 * Math.abs(Math.sin(number * 0.37) * Math.sin(number * 0.093 + 0.6));
				const there = Math.min(1, Math.max(0, (sound * 1.15 - to) / 0.1));
				const size = (0.1 + (0.2 + 1.2 * near + 14 * near * near * reach) * wave * voice * (1 + from.loud)) * Math.sqrt(1 - bend) * there;
				const radius = (0.05 + 0.05 * near) * Math.min(1, there * 2) * (1 - bend * 0.3) + 1e-5;
				part.scale.setScalar(radius);
				stretch.setX(i, size / 2 / radius);
				part.updateMatrix();
				object.setMatrixAt(i, part.matrix);
				const place = 10 * Math.max(0, 1 - near / 0.68);
				const [hue, next] = [hues[Math.floor(place)], hues[Math.min(hues.length - 1, Math.floor(place) + 1)]];
				if (hue && next) object.setColorAt(i, colour.lerpColors(hue, next, place % 1));
			}
			object.instanceMatrix.needsUpdate = stretch.needsUpdate = true;
			if (object.instanceColor) object.instanceColor.needsUpdate = true;
		}
	};
}
