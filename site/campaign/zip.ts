import { crc32 } from 'node:zlib';

/** The day written on every file, so that the same files always make the same archive. */
const DAY = { year: 2026, month: 12, day: 17 };
const DATE = ((DAY.year - 1980) << 9) | (DAY.month << 5) | DAY.day;
/** Names are in UTF-8. */
const FLAGS = 0x0800;
const VERSION = 20;

const numbers = (...fields: [value: number, size: 2 | 4][]): Buffer => {
	const bytes = Buffer.alloc(fields.reduce((sum, [, size]) => sum + size, 0));
	let at = 0;
	for (const [value, size] of fields) at = size === 2 ? bytes.writeUInt16LE(value, at) : bytes.writeUInt32LE(value >>> 0, at);
	return bytes;
};

/** A zip archive whose bytes depend on nothing but the names and the contents: nothing is compressed, since a compressor may change with its version. */
export function zip(files: readonly (readonly [name: string, bytes: Uint8Array])[]): Buffer {
	const bodies: Buffer[] = [];
	const entries: Buffer[] = [];
	let offset = 0;
	for (const [path, bytes] of files) {
		const name = Buffer.from(path);
		const common = [[FLAGS, 2], [0, 2], [0, 2], [DATE, 2], [crc32(bytes), 4], [bytes.length, 4], [bytes.length, 4], [name.length, 2], [0, 2]] as [number, 2 | 4][];
		const body = Buffer.concat([numbers([0x04034b50, 4], [VERSION, 2], ...common), name, bytes]);
		entries.push(Buffer.concat([numbers([0x02014b50, 4], [(3 << 8) | VERSION, 2], [VERSION, 2], ...common, [0, 2], [0, 2], [0, 2], [(0o100644 << 16) >>> 0, 4], [offset, 4]), name]));
		bodies.push(body);
		offset += body.length;
	}
	const directory = Buffer.concat(entries);
	return Buffer.concat([...bodies, directory, numbers([0x06054b50, 4], [0, 2], [0, 2], [files.length, 2], [files.length, 2], [directory.length, 4], [offset, 4], [0, 2])]);
}
