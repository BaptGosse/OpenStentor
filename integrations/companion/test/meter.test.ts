import { describe, expect, it } from 'vitest'
import { dbToFraction, drawBar } from '../src/meter.js'

describe('dbToFraction', () => {
	it('maps -60 dB to 0 and 0 dB to 1, clamped', () => {
		expect(dbToFraction(-60)).toBe(0)
		expect(dbToFraction(-30)).toBe(0.5)
		expect(dbToFraction(0)).toBe(1)
		expect(dbToFraction(6)).toBe(1)
		expect(dbToFraction(-120)).toBe(0)
		expect(dbToFraction(Number.NEGATIVE_INFINITY)).toBe(0)
	})
})

describe('drawBar', () => {
	function pixel(bar: ReturnType<typeof drawBar>, row: number): number[] {
		const bytes = Buffer.from(bar.data, 'base64')
		const offset = row * bar.width * 4
		return [...bytes.subarray(offset, offset + 4)]
	}

	it('fills the buffer with RGBA pixels along the right edge', () => {
		const bar = drawBar(0.5, false, 72, 72)
		expect(Buffer.from(bar.data, 'base64')).toHaveLength(bar.width * bar.height * 4)
		expect(bar.x + bar.width).toBeLessThanOrEqual(72)
		expect(bar.height).toBe(72)
	})

	it('lights the bottom half only at 50 percent', () => {
		const bar = drawBar(0.5, false, 72, 72)
		expect(pixel(bar, 71)).toEqual([0x00, 0xb8, 0x00, 0xff])
		expect(pixel(bar, 10)).toEqual([0x22, 0x22, 0x28, 0xff])
	})

	it('turns red at the top and when clipping', () => {
		expect(pixel(drawBar(1, false, 72, 72), 0)).toEqual([0xdd, 0x19, 0x19, 0xff])
		expect(pixel(drawBar(0.3, true, 72, 72), 71)).toEqual([0xdd, 0x19, 0x19, 0xff])
	})

	it('is empty at zero', () => {
		expect(pixel(drawBar(0, false, 72, 72), 71)).toEqual([0x22, 0x22, 0x28, 0xff])
	})
})
