import { expect, test } from 'bun:test';
import { webpSize } from '../src/lib/server/webp.ts';

const header = (kind: string, rest: number[]) => new Uint8Array([...'RIFF\0\0\0\0WEBP'].map((c) => c.charCodeAt(0)).concat([...kind].map((c) => c.charCodeAt(0)), rest, Array(16).fill(0)));

test('the size of an extended WebP is read from its canvas', () => {
	expect(webpSize(header('VP8X', [10, 0, 0, 0, 16, 0, 0, 0, 0x37, 0x04, 0x00, 0xa3, 0x06, 0x00]))).toEqual({ width: 1080, height: 1700 });
});

test('the size of a lossy WebP is read from its first frame', () => {
	expect(webpSize(header('VP8 ', [0, 0, 0, 0, 0, 0, 0, 0x9d, 0x01, 0x2a, 0x00, 0x05, 0x20, 0x03]))).toEqual({ width: 1280, height: 800 });
});

test('another file has no size', () => {
	expect(webpSize(new Uint8Array(40))).toBeNull();
});
