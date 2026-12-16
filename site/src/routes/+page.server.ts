import { quickInstall } from '#lib/install.ts';
import { REPOSITORY_URL } from '#lib/config.ts';
import type { Part } from '#lib/desk.ts';
import { docs } from '#lib/server/docs.ts';
import { latestRelease } from '#lib/server/releases.ts';
import { screenshot } from '#lib/server/screenshots.ts';

const STEPS: { part: Part; page: string; title: string; text: string }[] = [
	{
		part: 'display',
		page: 'Console',
		title: 'The desk, on your screen',
		text: 'The Console page draws your desk and keeps it in step. Move a fader or mute a microphone, and the same thing happens in the application.'
	},
	{
		part: 'strips',
		page: 'Channels',
		title: 'One column for each channel',
		text: 'Pick a channel to set its gain, phantom power, colour and processing. A value whose unit has not been checked against the real display is marked as unverified.'
	},
	{
		part: 'pads',
		page: 'Pads',
		title: 'Sixty-four pads',
		text: 'Rename and recolour the pads of all eight banks, choose how each sound plays, trim it, or give it another file. Other audio formats are converted for you.'
	},
	{
		part: 'headphones',
		page: 'Mixes',
		title: 'What each output hears',
		text: 'Every headphone, USB and Bluetooth output has its own mix. You can mute a source on one of them and leave the others alone. Levels are read only for now.'
	},
	{
		part: 'record',
		page: 'Recordings',
		title: 'The recorder',
		text: 'See where the console records, how much space is left and what is already on the card.'
	},
	{
		part: 'desk',
		page: 'Shows',
		title: 'All of it, in one file',
		text: 'Save the complete state of the console to your computer. Wi-Fi passwords and account credentials are removed unless you ask to keep them.'
	}
];

export async function load() {
	const state = await latestRelease();
	const release = state.status === 'released' ? state.release : null;
	return {
		steps: STEPS.map((step) => ({ ...step, image: screenshot(step.page.toLowerCase()) })),
		released: release?.version ?? null,
		install: quickInstall(release, REPOSITORY_URL),
		installDoc: docs().some((d) => d.slug === 'install') ? 'install' : 'overview'
	};
}
