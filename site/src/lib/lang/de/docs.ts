import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DocsCopy } from '../types.ts';

export const DOCS: DocsCopy = {
	title: `${NAME}-Hilfe: Anleitungen, Installation und Automatisierung`,
	description: `Anleitungen für den ${COMPATIBLE} unter Linux, Installation und Nutzung von ${NAME}, unterstützte Systeme und Automatisierung per Skript.`,
	heading: 'Hilfe',
	guides: 'Anleitungen',
	using: 'Installieren und nutzen',
	pages: {
		install: {
			description: `${NAME} unter Linux installieren: Paket für Fedora, Debian oder Arch, AppImage, Flatpak oder Nix, dann die Einstellung, die das Einfrieren des Geräts verhindert.`,
			summary: 'Pakete, Paketquellen und Dateien für jedes System, Zugriff auf das Gerät und der Schutz vor dem Einfrieren.'
		},
		automation: {
			description: `Den ${COMPATIBLE} mit ${NAME} per Skript steuern: Kommandozeile, lokaler Socket, WebSocket, OSC und MIDI, mit Beispielen für Shell, Python, OBS und Stream Deck.`,
			summary: 'Kommandozeile, lokaler Socket, WebSocket, OSC und MIDI, mit Beispielen für Shell, Python, OBS und Stream Deck.'
		},
		platforms: {
			description: `Für welche Systeme und Prozessoren ${NAME} gebaut wird, was unter Linux, Windows, macOS und BSD anders ist und was mit einem echten Gerät bisher erprobt wurde.`,
			summary: 'Die unterstützten Systeme und Prozessoren, was sie unterscheidet und was an einem echten Gerät erprobt wurde.'
		}
	},
	search: 'Die Hilfe durchsuchen',
	navigation: 'Hilfe',
	onThisPage: 'Auf dieser Seite',
	table: 'Tabelle',
	soon: `${NAME} ist noch nicht erschienen. Diese Seite ist für die erste Version geschrieben: Die Dateien, Befehle und Paketquellen, die sie nennt, funktionieren vorher nicht.`,
	repository: '{file} im Repository',
	results: {
		title: 'Suche',
		found: { one: '{count} Abschnitt für „{query}“', other: '{count} Abschnitte für „{query}“' },
		none: 'Nichts enthält „{query}“.',
		failed: 'Der Suchindex konnte nicht geladen werden. Tippe erneut, um es noch einmal zu versuchen.',
		in: 'in {page}'
	}
};
