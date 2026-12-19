import { NAME } from '#lib/brand.ts';
import type { TourCopy } from '../types.ts';

export const TOUR: TourCopy = {
	title: `A tour of ${NAME}`,
	description: `${NAME} page by page, in pictures of the application itself: console, channels, pads, mixes, recordings, shows, computer audio, broadcast and settings.`,
	heading: 'A tour of the application',
	lead: 'These are the pages of the application, as they look with the simulated console. Each picture follows your light or dark theme.',
	simple: 'Simple mode',
	advanced: 'Advanced mode',
	advancedNote: 'Advanced mode shows more controls and the values the console stores. It never moves anything by itself.',
	pages: {
		console: {
			title: 'Console',
			text: 'The first page shows your console as it is: the six channels, their levels and their keys. Pick a channel to set it up.',
			alt: 'The Console page: a drawing of the console with its faders, levels and keys.'
		},
		channels: {
			title: 'Channels',
			text: 'Choose the source, the microphone and the voice processing, and watch the level while you speak. The page tells you when a channel clips, or when a condenser microphone has no 48 V.',
			alt: 'The Channels page: the gain knob ringed by its level, the source, the microphone and the voice processing.'
		},
		pads: {
			title: 'Pads',
			text: 'The pads are laid out like the ones on the console, with their colours. Pick one to trim its sound, set its gain and choose what a press does.',
			alt: 'The Pads page: the eight coloured pads of a bank and the settings of the sound of one of them.'
		},
		mixes: {
			title: 'Mixes',
			text: 'Choose an output: headphones, speakers, the computer or a call. A grey line under the title says who hears it and what its mode means. Raise or lower what it hears; a source can follow its fader or have a level of its own in that mix.',
			alt: 'The Mixes page: the outputs at the top, a line that says who hears the chosen one, and a fader for each source.'
		},
		recordings: {
			title: 'Recordings',
			text: 'See the recordings on the card, copy the ones you tick to the computer, and listen to a copy with “Listen on this computer”. While the console records, the time is shown large, with what is left on the card.',
			alt: 'The Recordings page: the list of recordings on the card and the controls to copy them.'
		},
		shows: {
			title: 'Shows',
			text: 'A show is a saved setup of the console. Compare it with the current settings before you restore it.',
			alt: 'The Shows page: the saved shows and a drawing of the console as one of them would set it.'
		},
		computer: {
			title: 'Computer',
			text: 'Four tabs. Playback: each channel of the console is a band, and each application a line with its volume and its mute key; drag a line to another band. Virtual channels: one microphone made of your channels, cleaned for Discord or OBS. Microphones and Checks complete it. Playback needs Linux with PipeWire.',
			alt: 'The Computer page, Playback tab: a band for each channel of the console, with a line for each application that plays on it.'
		},
		broadcast: {
			title: 'Broadcast',
			text: 'Everything that leaves the application, in four tabs: Radio, Local network, Mixes and Guests. The top line says what is on air, with a key that stops it. Radio opens on the key to go on air, then the servers as lines. Right after it, the OBS page switches scenes from the pads and runs compositions.',
			alt: 'The Broadcast page, Radio tab: the key to go on air, the show name and the list of radio servers.'
		},
		settings: {
			title: 'Settings',
			text: 'Everything about the console and the application is in one list, with a search at the top. Type a word such as “night” and the matching setting comes first.',
			alt: 'The Settings page: the search field, the list of sections and the open section.'
		}
	},
	extras: {
		network: {
			title: 'Local network',
			text: 'One line for each way of listening: a switch, what turning it on does and for whom, its state in words, its address and “Copy the address”. Its settings open in place.',
			alt: 'The Local network tab with the first line on: its address, the key that copies it and its settings opened under it.'
		},
		desk: {
			title: 'Mixes, made on this computer',
			text: 'The Mixes tab is a mixing desk for this computer: a strip for each channel of the console, with its key, its fader, its meter and its mute key, and a master. A mix can be what the radio or an output sends.',
			alt: 'The Mixes tab of Broadcast: a strip for each channel of the console, and the master strip.'
		},
		deskAdvanced: {
			title: 'The desk in advanced mode',
			text: 'Advanced mode adds a pan under each key and the limiter. Under the desk come the effects of one channel, the delay of the mix and its presets.',
			alt: 'The Mixes tab of Broadcast in advanced mode: the pan of each channel and, under the desk, the effects of one channel.'
		}
	}
};
