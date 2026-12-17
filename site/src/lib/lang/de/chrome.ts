import { NAME } from '#lib/brand.ts';
import type { Chrome } from '../types.ts';

export const CHROME: Chrome = {
	features: 'Funktionen',
	docs: 'Hilfe',
	guides: 'Anleitungen',
	linux: 'Den RØDECaster Pro II unter Linux nutzen',
	tests: 'Tests',
	download: 'Download',
	main: 'Hauptnavigation',
	more: 'Fußbereich',
	motto: ['Laut, klar', 'und frei wie der Wind'],
	story: 'In der Ilias hatte Stentor die Stimme von fünfzig Männern. Fünfzig Balken, eine Stimme.',
	brandStory: 'Wie das Logo entstand',
	brand: 'Logo und Gestaltung',
	skip: 'Zum Inhalt springen',
	legal:
		`${NAME} ist ein unabhängiges Projekt. Es ist nicht mit RØDE Microphones verbunden und wird von diesem Unternehmen weder gebilligt noch unterstützt. RØDE und RØDECaster sind Marken ihres Inhabers. Die auf dieser Website gezeigte Konsole ist der RØDECaster Pro II, entwickelt und hergestellt von RØDE.`,
	licence: ['Freie Software unter der', 'Mozilla Public License, Version 2.0'],
	reserved: 'Alle Rechte an Name und Logo vorbehalten.',
	source: 'Quellcode',
	sourceSoon: 'Der Quellcode wird mit der ersten Version veröffentlicht.',
	thirdParty: 'Werke Dritter',
	language: 'Sprache',
	languages: 'Sprachen',
	theme: 'Farbschema',
	themes: { system: 'System', light: 'Hell', dark: 'Dunkel' },
	breadcrumb: 'Brotkrümelnavigation',
	legalNotice: 'Impressum und Datenschutz',
	english: 'auf Englisch',
	social: `${NAME}, unabhängige Software für die RØDECaster Pro II, eine von RØDE entworfene und gebaute Konsole.`,
	byline: 'Für die RØDECaster Pro II von RØDE. Unabhängiges Projekt.',
	errors: {
		missing: {
			title: 'Diese Seite gibt es nicht',
			seo: 'Seite nicht gefunden',
			text: 'Vielleicht ist sie mit einer neuen Version der Dokumentation umgezogen. Such sie in der [Hilfe](docs) oder fang auf der [Startseite](home) von vorn an.'
		},
		failed: 'Diese Seite konnte nicht angezeigt werden',
		home: 'Zur Startseite'
	}
};
