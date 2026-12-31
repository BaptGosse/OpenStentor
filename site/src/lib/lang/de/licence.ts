import { NAME } from '#lib/brand.ts';
import type { LicenceCopy } from '../types.ts';

export const LICENCE: LicenceCopy = {
	title: 'Lizenz und vorbehaltene Rechte',
	description: `Was die Mozilla Public License 2.0 dir mit dem Code von ${NAME} erlaubt, was sie dafür verlangt und was vorbehalten bleibt, mit Beispielen.`,
	heading: 'Die Lizenz in einfachen Worten',
	lead: `Der Code von ${NAME} ist freie Software unter der Mozilla Public License 2.0. Name und Zeichen stehen nicht unter dieser Lizenz. Hier steht, was beide erlauben, mit Beispielen.`,
	advice: 'Diese Seite ist keine Rechtsberatung: Verbindlich sind nur die Texte, die unten verlinkt sind.',
	mpl: {
		title: 'Der Code: Mozilla Public License 2.0',
		text: `Sie gilt für den Quellcode von ${NAME}. Ihre Regel wirkt Datei für Datei: Die Dateien des Projekts bleiben frei, und was du selbst schreibst, bleibt deins.`,
		may: {
			title: 'Du darfst',
			items: [
				'Ihn für jeden Zweck nutzen, zu Hause oder bei der Arbeit, ohne zu bezahlen.',
				'Ihn lesen, kopieren, ändern und weitergeben, verändert oder nicht.',
				'Ihn mit deinem eigenen Code zu einem größeren Programm verbinden und dieses Programm zu Bedingungen deiner Wahl weitergeben, solange die Dateien des Projekts unter der MPL bleiben.',
				'Neue Dateien, die du schreibst und die keinen Code des Projekts enthalten, unter jede beliebige Lizenz stellen.',
				'Dich auf eine Patentlizenz verlassen: Jeder Beitragende gewährt auch die eigenen Patente, die sein Code braucht. Wer klagt und behauptet, die Software verletze ein Patent, verliert die Rechte, die die Lizenz gab (Abschnitt 5.2).'
			]
		},
		asks: {
			title: 'Dafür, wenn du ihn weitergibst',
			text: 'Ihn nutzen oder für dich selbst ändern verlangt nichts. Diese Bedingungen gelten, wenn du anderen eine Kopie gibst, als Quellcode oder als Programm.',
			items: [
				'Die Dateien des Projekts, die du weitergibst, verändert oder nicht, bleiben unter der MPL 2.0.',
				'Wer das Programm von dir bekommt, kann den Quellcode dieser Dateien bekommen, höchstens zu den Kosten der Übermittlung, und du sagst ihm, wie.',
				'Die Hinweise bleiben: Lizenz, Urheberrechtszeilen und Haftungsausschlüsse bleiben, wie sie sind (Abschnitt 3.4).',
				'Schränke die Rechte nicht ein, die die Lizenz denen gibt, die ihn von dir bekommen.'
			]
		},
		not: {
			title: 'Was sie nicht gibt',
			items: [
				'Kein Recht an Name, Logo oder anderen Zeichen des Projekts: Das sagt die Lizenz selbst (Abschnitt 2.3).',
				'Keine Gewährleistung: Die Software kommt, wie sie ist, und ihre Beitragenden haften nicht für das, was sie tut (Abschnitte 6 und 7).'
			]
		}
	},
	reserved: {
		title: 'Was vorbehalten bleibt',
		text: 'Diese Dinge stehen nicht unter der MPL. Sie gehören {holder}, alle Rechte vorbehalten. [Die Seite des Logos](brand) bietet ihre Dateien und die Regeln für ihren Gebrauch.',
		items: [`Der Name ${NAME}.`, 'Sein Logo, der Drehregler mit seinen dreizehn Balken.', 'Die Stimme, die fünfzig Balken.', 'Sein Motto.', 'Die Zeichnungen in `assets/logo` und `assets/icons` und die Richtlinien in `docs/brand`.'],
		tokens: 'Die übrigen Dateien dieser Ordner, `tokens.css`, `tokens.json` und die Skripte, stehen unter der Lizenz des Codes.',
		consoles: 'Die Konsolen, die in der Anwendung, ihren Bildern und den Richtlinien gezeichnet sind, sind Produkte von RØDE. Ihr Aussehen gehört nicht uns: Nichts hier und nichts in der Lizenz des Codes gibt dir ein Recht daran.'
	},
	examples: {
		title: 'Beispiele',
		text: 'Jede Antwort folgt aus der MPL 2.0 und aus `TRADEMARKS.md`. „Erst fragen“ heißt, dass du eine schriftliche Erlaubnis brauchst.',
		verdicts: { yes: 'Ja', if: 'Ja, wenn', ask: 'Erst fragen' },
		cases: {
			use: { case: 'Es für Sendungen nutzen, die Geld einbringen, oder bei der Arbeit', answer: 'Die Nutzung verlangt nichts, egal wofür.' },
			package: { case: 'Es für eine Linux-Distribution oder einen Store paketieren', answer: 'Mit Name und Icon und nur mit den Änderungen, die das Paketieren braucht. Sag, wo es den Quellcode gibt, deine Patches eingeschlossen.' },
			video: { case: 'Ein Video-Tutorial machen, das die Anwendung zeigt', answer: 'Sie zeigen, erklären und nennen braucht keine Erlaubnis. Name und Logo dürfen so erscheinen, wie sie sind.' },
			article: { case: 'Einen Artikel mit dem Logo schreiben', answer: 'Nimm die Dateien von [der Seite des Logos](brand) und verwende sie so, wie sie gezeichnet sind, nach ihren Regeln.' },
			fork: {
				case: 'Deine eigene Version veröffentlichen, unter anderem Namen und Icon',
				answer: `Die Dateien des Projekts, die du geändert hast, bleiben unter der MPL, mit verfügbarem Quellcode. Deine Version bekommt ihren eigenen Namen, ihr eigenes Icon und ihre eigene Anwendungskennung und darf sagen, dass sie „auf ${NAME} basiert“.`
			},
			file: {
				case: 'Eine seiner Dateien oder ein ganzes Crate in ein anderes Programm übernehmen, auch ein geschlossenes',
				answer: 'Dieser Code bleibt unter der MPL: Behalte seine Hinweise und mach seinen Quellcode, mit deinen Änderungen, für alle verfügbar, die dein Programm bekommen. Deine eigenen Dateien können unter der Lizenz deiner Wahl stehen.'
			},
			support: { case: 'Support oder Installation verkaufen', answer: `Mach klar, dass das Angebot allein von dir kommt (Abschnitt 3.5), lass dir deine Arbeit bezahlen und nicht ${NAME} selbst, und erwecke nicht den Eindruck, dass das Projekt dich gutheißt.` },
			renamed: { case: `Eine veränderte Version veröffentlichen, die weiter ${NAME} heißt`, answer: 'Eine veränderte Version bekommt ihren eigenen Namen, ihr eigenes Icon und ihre eigene Anwendungskennung. Nur die Änderungen, die das Paketieren braucht, behalten den Namen.' },
			sell: { case: `${NAME} oder ein darauf aufbauendes Produkt unter seinem Namen oder Logo verkaufen`, answer: 'Die Lizenz des Codes erlaubt den Verkauf, aber Name und Zeichen brauchen eine schriftliche Erlaubnis.' },
			approved: { case: 'Dein Produkt als vom Projekt unterstützt oder gutgeheißen darstellen', answer: `Das braucht eine schriftliche Erlaubnis. Im Fließtext zu sagen, dass es „mit ${NAME} funktioniert“, braucht keine.` },
			signs: { case: 'Logo, Stimme oder Motto für dein eigenes Projekt verwenden', answer: 'Sie gehören ihrem Inhaber, alle Rechte vorbehalten, und stehen nicht unter der MPL.' }
		}
	},
	texts: {
		title: 'Die verbindlichen Texte',
		licence: 'Die Mozilla Public License 2.0 im vollen Wortlaut',
		faq: 'Fragen und Antworten zur MPL 2.0, von Mozilla',
		trademarks: '`TRADEMARKS.md`, die Regeln für Name und Zeichen',
		credits: 'Die Werke anderer in diesen Seiten behalten ihre eigenen Lizenzen: siehe [die Werke Dritter](credits).'
	}
};
