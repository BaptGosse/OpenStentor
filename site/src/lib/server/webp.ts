export interface Size {
	width: number;
	height: number;
}

/** Size of a WebP image, read from its header. */
export function webpSize(bytes: Uint8Array): Size | null {
	const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
	const text = (at: number) => String.fromCharCode(...bytes.subarray(at, at + 4));
	if (bytes.length < 30 || text(0) !== 'RIFF' || text(8) !== 'WEBP') return null;
	const long = (at: number) => view.getUint16(at, true) | (view.getUint8(at + 2) << 16);
	switch (text(12)) {
		case 'VP8X':
			return { width: long(24) + 1, height: long(27) + 1 };
		case 'VP8 ':
			return { width: view.getUint16(26, true) & 0x3fff, height: view.getUint16(28, true) & 0x3fff };
		case 'VP8L': {
			const bits = view.getUint32(21, true);
			return { width: (bits & 0x3fff) + 1, height: ((bits >> 14) & 0x3fff) + 1 };
		}
		default:
			return null;
	}
}
