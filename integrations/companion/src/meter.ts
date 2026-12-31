export const METER_RANGE_DB = 60

export function dbToFraction(db: number): number {
	if (!Number.isFinite(db)) return 0
	return Math.min(1, Math.max(0, (db + METER_RANGE_DB) / METER_RANGE_DB))
}

export interface Bar {
	/** Base64 of RGBA pixels, `width` by `height`. */
	data: string
	x: number
	y: number
	width: number
	height: number
}

const TRACK: [number, number, number] = [0x22, 0x22, 0x28]
const GREEN: [number, number, number] = [0x00, 0xb8, 0x00]
const ORANGE: [number, number, number] = [0xff, 0x7a, 0x00]
const RED: [number, number, number] = [0xdd, 0x19, 0x19]

/** A vertical bar along the right edge of a key, filled from the bottom up to `fraction`. */
export function drawBar(fraction: number, clip: boolean, keyWidth: number, keyHeight: number): Bar {
	const width = Math.max(6, Math.round(keyWidth / 8))
	const height = keyHeight
	const filled = Math.round(Math.min(1, Math.max(0, fraction)) * height)
	const pixels = Buffer.alloc(width * height * 4)
	for (let row = 0; row < height; row++) {
		const fromBottom = height - 1 - row
		const level = (fromBottom + 1) / height
		const isOn = fromBottom < filled
		const colour = !isOn ? TRACK : clip || level > 0.9 ? RED : level > 0.75 ? ORANGE : GREEN
		for (let column = 0; column < width; column++) {
			const offset = (row * width + column) * 4
			pixels[offset] = colour[0]
			pixels[offset + 1] = colour[1]
			pixels[offset + 2] = colour[2]
			pixels[offset + 3] = 0xff
		}
	}
	return { data: pixels.toString('base64'), x: keyWidth - width - 2, y: 0, width, height }
}
