import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { FeaturesCopy } from '../types.ts';

export const FEATURES: FeaturesCopy = {
	title: `${NAME} features for the ${COMPATIBLE}`,
	description: `The features of the ${COMPATIBLE}, with what works today in ${NAME} on Linux, what is still under test and what can only be done on the console.`,
	heading: 'Features',
	lead: `A few pages of the application, then the list of everything the console does and how much of it ${NAME} covers. “Simulator” means the feature works with the built-in simulated console and has yet to be confirmed on a real one. “Console only” means there is nothing for a computer to do.`,
	looks: {
		pads: {
			title: 'The sounds of the pads',
			text: 'You can trim the silence, add a fade at the start or the end, change the gain and choose what happens when you press. The pads are laid out as on the console, in their own colours.',
			alt: 'The Pads page: the eight coloured pads of a bank, and the sound of “Applause” with its trim and fade handles, its gain and what a press does.'
		},
		mixes: {
			title: 'One mix per output',
			text: 'Pick a pair of headphones, the speakers or a call, then raise or lower what is heard there. When the cap is only an outline, the source follows its fader. When it is white, it has a separate level in this mix.',
			alt: 'The Mixes page: the headphones, speakers and calls at the top, and one fader for each source that the first headphones hear.'
		},
		recordings: {
			title: 'Recording',
			text: 'While the console records, the time is shown large, with the number of hours left on the card. The list of recordings is beside it: tick the ones you want to copy to the computer.',
			alt: 'The Recordings page while the console records: a red ring around the time, with Stop and Marker, and the list of the recordings on the card.'
		},
		cuts: {
			title: 'Cutting a recording',
			text: 'Listen to your copy, cut the start, the end or a passage, then export the result at the volume podcast platforms ask for. The cuts only apply to the export, so you keep the whole copy.',
			alt: 'An episode open on the Recordings page: its waveform in colours, with the markers, the passages already cut, and one more about to go.'
		},
		computer: {
			title: 'One application per fader',
			text: 'Drag the music or the game to the fader you want. Each application also keeps its own volume. This needs Linux, with PipeWire.',
			alt: 'The Computer page: one strip for each fader, with the applications that play there and the volume of each.'
		},
		shows: {
			title: 'Saved shows',
			text: 'A show appears as a drawing of the console, with its faders in place and its pads in colour. You can compare it with the current settings before you restore it.',
			alt: 'The Shows page: two saved shows, and a drawing of the console as “Solo” would set it.'
		}
	},
	today: 'What works today',
	point: 'The full list',
	state: 'State',
	all: 'All',
	states: { available: 'Available', partial: 'Partial', planned: 'Planned', 'out-of-scope': 'Out of scope', 'console-only': 'Console only' },
	search: 'Search the features',
	shown: { one: '{count} feature shown', other: '{count} features shown' },
	feature: 'Feature',
	stateIn: `State in ${NAME}`,
	notes: 'Notes',
	simulator: 'Simulator',
	where: {
		console: 'On the console only',
		app: 'In the official app only',
		both: 'On the console and in the official app',
		none: 'Not in the official tools',
		tree: 'In the console state only',
		article: 'help article'
	},
	since: {
		launch: 'from launch',
		firmware: 'from firmware {version}',
		app: 'from app {version}',
		duo: 'from the launch of the Duo',
		beta: 'beta',
		persistent: 'persistent',
		moreControl: 'more control from {version}',
		final: 'final in {version}'
	},
	nothing: 'No feature matches. Remove a word or choose “All”.',
	leftOut: 'Left out on purpose'
};
