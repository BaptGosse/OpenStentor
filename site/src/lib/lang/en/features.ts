import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { FeaturesCopy } from '../types.ts';

export const FEATURES: FeaturesCopy = {
	title: `${NAME} features for the ${COMPATIBLE}`,
	description: `Every feature of the ${COMPATIBLE}, with what ${NAME} covers today, what it does in tests only and what stays on the console.`,
	heading: 'Features',
	lead: `What the console can do, and where ${NAME} stands on each point. “Simulator” means the feature works with the built-in simulated console and has yet to be confirmed on a real one. “Console only” means there is nothing for a computer to do.`,
	looks: {
		pads: {
			title: 'Shape every sound.',
			text: 'Cut the silence, fade in, fade out, and choose what a press does. The pads are where your fingers expect them, with the colours of the console.',
			alt: 'The Pads page: the eight coloured pads of a bank, and the waveform of “Applause” with its trim handles and its fades.'
		},
		mixes: {
			title: 'Ask what they should hear.',
			text: 'Pick an output, then set its mix. An outlined cap follows its fader. A white one has a level of its own, for these ears only.',
			alt: 'The Mixes page: the headphones, speakers and calls at the top, and one fader for each source that “Headphones 2” hears.'
		},
		recordings: {
			title: 'See that it is recording.',
			text: 'The time, large, in a ring that counts the seconds, and how many hours the card still has. Tick the recordings you want and copy them.',
			alt: 'The Recordings page: a red ring around the time, 47:12, with Stop and Marker, and the list of the recordings on the card.'
		},
		computer: {
			title: 'Put each application on a fader.',
			text: 'Drag the music, the game or the call to the fader you want it on. Each one keeps a volume of its own. For Linux, with PipeWire.',
			alt: 'The Computer page: one strip for each fader, and the music application being dragged to the Music strip.'
		},
		shows: {
			title: 'Look at a show before you bring it back.',
			text: 'Every show is drawn as the console would be. Compare it with what you have now, then restore it.',
			alt: 'The Shows page: two saved shows, and a drawing of the console as “Solo” would set it.'
		}
	},
	today: 'What works today',
	point: 'Point by point',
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
