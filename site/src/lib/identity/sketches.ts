import capOnChannels from '../../../../assets/logo/sketches/fader-cap-on-channels.svg?no-inline';
import eightPads from '../../../../assets/logo/sketches/eight-pads.svg?no-inline';
import eleven from '../../../../assets/logo/sketches/eleven-bars.svg?no-inline';
import fifteen from '../../../../assets/logo/sketches/fifteen-bars.svg?no-inline';
import inColours from '../../../../assets/logo/sketches/open-knob-in-colours.svg?no-inline';
import lamps from '../../../../assets/logo/sketches/knob-and-level-lamps.svg?no-inline';
import onAir from '../../../../assets/logo/sketches/on-air.svg?no-inline';
import openKnob from '../../../../assets/logo/sketches/open-knob.svg?no-inline';
import padOnAir from '../../../../assets/logo/sketches/pad-on-air.svg?no-inline';
import padsAndKnob from '../../../../assets/logo/sketches/eight-pads-around-a-knob.svg?no-inline';
import ringOfSound from '../../../../assets/logo/sketches/ring-of-sound.svg?no-inline';
import sound from '../../../../assets/logo/sketches/knob-turns-the-sound.svg?no-inline';
import threeFaders from '../../../../assets/logo/sketches/three-faders.svg?no-inline';
import mark from '../../../../assets/logo/openstentor-mark.svg?no-inline';
import voice from '../../../../assets/logo/openstentor-voice.svg?no-inline';

/** The drawings the mark comes from, in the order they led to each other, and the files it ended as. */
export const LINE = { openKnob, eightPads, inColours, ringOfSound, sound, fifteen, eleven, mark, voice };

/** The drawings that led nowhere. */
export const ASIDE = { onAir, capOnChannels, threeFaders, padOnAir, padsAndKnob, lamps };
export type AsideId = keyof typeof ASIDE;
