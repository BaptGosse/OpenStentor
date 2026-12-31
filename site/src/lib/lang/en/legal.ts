import { NAME } from '#lib/brand.ts';
import { LICENCE_URL } from '#lib/config.ts';
import { HOST, mailto } from '#lib/legal/publisher.ts';
import type { Block, Write } from '#lib/legal/types.ts';
import type { LegalCopy } from '../types.ts';
import { WORDS } from './guides.ts';

const write: Write = (publisher, held, source) => {
	const named = publisher.form === 'named' ? publisher : undefined;
	const complete = Boolean(named?.address && named.telephone);
	const mail = named?.email;

	const identity: Block[] = named
		? [
				{
					facts: [
						['Publisher', `${named.name}, a private person, outside any professional activity`],
						['Director of publication', named.name],
						...(named.address ? ([['Address', named.address]] as [string, string][]) : []),
						...(named.telephone ? ([['Telephone', named.telephone]] as [string, string][]) : []),
						['Contact', mail ? `${mailto(mail)}, or see [Writing and reporting](#contact)` : `${source.issues ? 'Through GitHub: see' : 'See'} [Writing and reporting](#contact)`]
					]
				},
				...(held && !complete
					? [{ p: 'The host knows the publisher’s address and telephone number, as French law provides for a person who does not publish as a professional activity (law of 21 June 2004, article 1-1, II).' }]
					: [])
			]
		: [
				{
					p: `This site is published outside any professional activity by a private person, who stays anonymous as French law allows (law of 21 June 2004, article 1-1, II).${held ? ' The host knows who they are and how to reach them.' : ''}`
				}
			];

	return {
		title: 'Legal notice',
		seoTitle: 'Legal notice and personal data',
		description: `Who publishes the ${NAME} site, who hosts it, what happens to your data, the licence of the code, the trademarks named and how to write to the project.`,
		lead: 'Who publishes this site, who hosts it and what becomes of your visit. Then the licence, the trademarks, the guarantees and how to write to the project.',
		home: 'Home',
		onThisPage: 'On this page',
		updated: 'Last updated: {date}.',
		languages: 'This page is written in French and translated into other languages. Should they differ, the French text prevails.',
		sections: [
			{
				id: 'publisher',
				title: 'The publisher',
				blocks: [...identity, { p: `The site presents ${NAME}, a free and open-source application. It sells nothing and shows no advertising.` }]
			},
			{
				id: 'host',
				title: 'The host',
				blocks: [
					{ p: 'GitHub hosts the pages, the package repositories and the files to download.' },
					{
						facts: [
							['Host', HOST.name],
							['Address', `${HOST.street}, United States`],
							['Telephone', 'GitHub states that it offers no telephone support'],
							['Contact', `[support.github.com](${HOST.support})`]
						]
					}
				]
			},
			{
				id: 'data',
				title: 'Your personal data',
				blocks: [
					{ p: 'The site asks you for nothing and does not follow you: no account, no form, no cookie, no audience measurement. Its pages load nothing from another service.' },
					{
						p: 'One trace remains, that of the host. GitHub records the IP address of every visitor for the security of its service, whether you have an account there or not. The package repositories are at the same address: your package manager leaves the same trace there when it looks for an update. The publisher of the site has no access to these logs, and only sees totals, such as the number of times a file was downloaded.'
					},
					{
						facts: [
							['Controller', `GitHub, Inc. (United States) or GitHub B.V. (Prins Bernhardplein 200, 1097 JB Amsterdam, Netherlands), according to its [privacy statement](${HOST.privacy})`],
							['Data', 'The IP address and the technical information your browser sends with it'],
							['Purpose', 'The security of the service'],
							['Legal basis', 'The legitimate interest of GitHub in protecting its service'],
							['Recipients', 'GitHub and its processors'],
							['Duration', 'GitHub gives no precise duration for these logs'],
							['Outside Europe', 'Possible transfer to the United States, under the Data Privacy Framework, which GitHub states it complies with, or the standard contractual clauses of the European Commission'],
							['Your rights', `Access, rectification, erasure, restriction and objection. For these logs the request goes to GitHub, which holds the data: privacy@github.com. For anything you write to the project, it goes to the publisher: see [Writing and reporting](#contact).`]
						]
					},
					{ p: 'If the answer does not satisfy you, you can [complain to the CNIL](https://www.cnil.fr/en/plaintes), the French authority, or to the one of your country.' },
					{
						p: `What you write to the project ${mail ? `by e-mail stays between you and the publisher, who uses it to answer you and improve the application, in their legitimate interest in keeping the project alive. To see it, correct it, have it erased or object to this use, write to ${mailto(mail)}. No account is needed.` : 'is used to answer you and improve the application, in the publisher’s legitimate interest in keeping the project alive.'}${source.issues ? ' What you write on GitHub is public and carries the name of your account; you can edit your messages, or ask for one to be removed.' : ''}`
					},
					{ p: 'The application works on your computer. It sends the publisher neither usage statistics nor error reports.' },
					{ p: 'The application contacts the site only when you ask it to: the button “Look for a new version” does it once, and the switch “Look once a day”, off until you turn it on, does it once a day at most while the application runs. A look is one ordinary request to openstentor.baptgosse.eu for the file `version.json`, which names the latest version. It carries the name OpenStentor and nothing else: no version, no system, no identifier. Like any visit to the site, it leaves the trace of the host described above, your IP address in the logs of GitHub. Nothing is downloaded or installed.' }
				]
			},
			{
				id: 'browser',
				title: 'What stays in your browser',
				blocks: [
					{ p: 'The site uses no cookie. It keeps three things in your browser, which never leave it and cannot be used to recognise you. They only serve to do what you ask for: the law therefore does not require your consent, and no banner appears.' },
					{
						ul: [
							'**The language you chose**, when you choose a language in the menu. It stays until you clear the data of the site in your browser (`site-language`, in local storage).',
							'**The theme you chose**, when you choose system, light or dark in the menu. It stays just as long (`site-theme`, in local storage).',
							'**Your place in the pages**, to find it again when you go back. It disappears with the tab (`sveltekit` keys, in session storage).'
						]
					}
				]
			},
			{
				id: 'reply',
				title: 'Right of reply',
				blocks: [
					{
						p: `If this site names you or points to you, you can reply on it free of charge. Ask within three months of the publication, ${named ? `writing to the director of publication ${mail ? `at ${mailto(mail)}` : 'as described in [Writing and reporting](#contact)'}` : `writing to [the host](${HOST.support}), which passes the request on to the publisher`}.`
					}
				]
			},
			{
				id: 'licence',
				title: 'The licence, the name and the logo',
				blocks: [
					{
						p: `The code of ${NAME} and of this site is free software under the [Mozilla Public License 2.0](${source.file('LICENSE') ?? LICENCE_URL}). You can use it, study it, change it and share it. If you distribute files you have changed, they stay under this licence.`
					},
					{
						p: `The name ${NAME}, the logo, the drawing of fifty bars and the motto are not part of that licence: all rights reserved. You can share the application as it is published, package it for a distribution and write about it. A modified version takes another name and another logo. ${source.file('TRADEMARKS.md') ? `[What is allowed, in detail](${source.file('TRADEMARKS.md')}).` : 'The detail of what is allowed will be published with the source code.'}`
					}
				]
			},
			{
				id: 'rode',
				title: 'RØDE and RØDECaster',
				blocks: [
					{ p: WORDS.independence },
					{ p: '**The console and its display.** The RØDECaster Pro II and the RØDECaster Duo are designed and made by RØDE. OpenStentor draws them, without any logo, so that people recognise the RØDE device they control. The display shown is not RØDE’s: the project composed its own. The licence of OpenStentor gives no right over the appearance of these devices.' },
					{ p: '**Talking to the console.** We wanted to use our own console on Linux. We studied how it communicates, for the sole purpose of making software that is compatible with it.' },
					{ p: '**What the project contains.** OpenStentor contains no code, picture or sound of RØDE’s application. The names and values that the console uses to communicate are there, because it understands no others.' },
					{ p: `**Do you hold a right here?** ${mail ? `Write to ${mailto(mail)}` : 'Write to the project ([Writing and reporting](#contact))'} and say which page or which file. We will answer you, and we will remove what must be removed.` }
				]
			},
			{
				id: 'components',
				title: 'The software and the typeface used',
				blocks: [
					{ p: 'The pages contain three.js, Svelte, SvelteKit, devalue and clsx, under the MIT licence, and the Radio Canada typeface, under the SIL Open Font License 1.1. Thanks to their authors. [Read the text of these licences](licences).' }
				]
			},
			{
				id: 'limits',
				title: 'Guarantees and liability',
				blocks: [
					{ p: `${NAME} is given free of charge and as it is, without warranty, under the terms of sections 6 and 7 of the Mozilla licence.` },
					{
						p: 'It controls a device made by someone else. It is young, some functions have not been tried on a real console yet, and an update of the console can change what works. Before a recording that matters, keep a copy of your settings and make a trial. The [list of features](features) says where each point stands, and the guide explains [how to keep the console from freezing](guide:linux#freeze).'
					},
					{ p: 'The pages of this site can contain mistakes, corrected once they are known. Links to other sites lead to pages the publisher does not control.' },
					{ p: 'Nothing here reduces the rights the law gives you, nor the liability the publisher cannot exclude, in particular for gross negligence or wilful misconduct, or for bodily injury.' }
				]
			},
			{
				id: 'contact',
				title: 'Writing and reporting',
				blocks: [
					{
						ul: [
							...(mail ? [`**A question, a fault, a mistake in a page**: write to ${mailto(mail)}. No account is needed.`] : []),
							...(source.issues
								? [`**In public**: [open an issue on GitHub](${source.issues}). It takes an account, and everyone can read it: put no password nor personal data in it.`]
								: mail
									? []
									: ['**A question, a fault, a mistake in a page**: the contact address of the project will be given here before the site opens.']),
							...(mail
								? ['**A security flaw or a private matter**: write to the same address, and give no detail of a flaw in the subject line.']
								: source.issues
									? ['**A security flaw or a private matter**: open an issue that only says you want a private exchange, without any detail.']
									: []),
							`**Content that seems unlawful to you, or that touches your rights**: report it ${mail ? 'to the same address' : source.issues ? 'the same way' : 'to the publisher'}, or [straight to the host](${HOST.abuse}).`
						]
					}
				]
			},
			{
				id: 'accessibility',
				title: 'Accessibility',
				blocks: [
					{
						p: `The site is designed to be used with a keyboard and with a screen reader. It does without animation if your system asks for it, and all its pages follow the light or dark theme of your system, or the one you choose in the menu. No audit has been made yet: if something stops you, ${mail ? `write to ${mailto(mail)}` : '[say so](#contact)'}, it will be treated as a fault of the software.`
					}
				]
			}
		]
	};
};

export const LEGAL: LegalCopy = { slug: 'legal', write };
