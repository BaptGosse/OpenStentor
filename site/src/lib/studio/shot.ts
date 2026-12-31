/** What the camera looks at and how, how the parts are lit and where the ring is. Every member can be interpolated. */
export interface Shot {
	/** The point of the drawing the camera looks at, and its height above the top of the console. */
	x: number;
	y: number;
	lift: number;
	/** Size on screen of one unit of the drawing at that point, in CSS pixels. */
	zoom: number;
	/** Where that point lands, in CSS pixels from the top left of the stage. */
	left: number;
	top: number;
	/** Degrees: 90 looks straight down, 0 from the front of the table. */
	elevation: number;
	azimuth: number;
	/** Angle of the lens, in degrees: long for the whole console, wide close to a part. */
	lens: number;
	/** Light of the studio, from 0 to 1, and direction of its soft boxes in degrees. */
	studio: number;
	sweep: number;
	/** Light of each family of lamps, from 0 to 1. */
	display: number;
	keys: number;
	pads: number;
	rings: number;
	encoder: number;
	record: number;
	switches: number;
	/** How far the sound of a voice has come to the first channel, from 0 to 1. */
	sound: number;
	/** Where the sound comes from: the far end of its line, from the key, in units of the scene. */
	comeX: number;
	comeY: number;
	comeZ: number;
	/** How much larger the line is: for a narrow window, which shows only its end. */
	comeLoud: number;
	/** The names of the applications, printed over the strips. */
	names: number;
	/** The ring of sound: place and radius on screen, behind the console, then how far it lies around a point. */
	ringLeft: number;
	ringTop: number;
	ringRadius: number;
	ringLaid: number;
	ringX: number;
	ringY: number;
	ringLift: number;
	ringTilt: number;
	ringTurn: number;
	ringAround: number;
	/** The circles travel to the middle, like a voice into a microphone; below zero they leave it, like sound sent out. */
	ringGather: number;
	ringLines: number;
	ringAlpha: number;
}

export const STILL: Shot = {
	x: 901, y: 728, lift: 0, zoom: 0.5, left: 720, top: 450, elevation: 90, azimuth: 0, lens: 17, studio: 1, sweep: 0,
	display: 1, keys: 1, pads: 1, rings: 1, encoder: 1, record: 1, switches: 1, sound: 0, comeX: -13, comeY: 1.6, comeZ: 10, comeLoud: 0, names: 0,
	ringLeft: 720, ringTop: 450, ringRadius: 320, ringLaid: 0, ringX: 1253, ringY: 400, ringLift: 2, ringTilt: 0, ringTurn: 0, ringAround: 100,
	ringGather: 0, ringLines: 1, ringAlpha: 0
};
