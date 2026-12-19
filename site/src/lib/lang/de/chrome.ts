import { NAME } from '#lib/brand.ts';
import type { Chrome } from '../types.ts';

export const CHROME: Chrome = {
	features: 'Funktionen',
	tour: 'Rundgang',
	docs: 'Hilfe',
	guides: 'Anleitungen',
	linux: 'Den RØDECaster Pro II unter Linux nutzen',
	tests: 'Tests',
	download: 'Download',
	main: 'Hauptnavigation',
	more: 'Fußbereich',
	motto: ['Laut, klar', 'und frei wie der Wind'],
	story: 'In der Ilias ruft Stentor so laut wie fünfzig Männer, deshalb hat die Zeichnung fünfzig Balken.',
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
	licencePage: 'Lizenz',
	footer: { app: 'Programm', docs: 'Dokumentation', project: 'Projekt', legal: 'Rechtliches' },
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
			text: 'Ihre Adresse hat sich vielleicht geändert, als die Dokumentation aktualisiert wurde. Such sie in der [Hilfe](docs) oder fang auf der [Startseite](home) von vorn an.'
		},
		failed: 'Diese Seite konnte nicht angezeigt werden',
		home: 'Zur Startseite'
	}
};
