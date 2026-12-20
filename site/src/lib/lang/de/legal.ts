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
						['Herausgeber', `${named.name}, Privatperson, nicht im Rahmen einer beruflichen Tätigkeit`],
						['Verantwortlich für den Inhalt (directeur de la publication)', named.name],
						...(named.address ? ([['Adresse', named.address]] as [string, string][]) : []),
						...(named.telephone ? ([['Telefon', named.telephone]] as [string, string][]) : []),
						['Kontakt', mail ? `${mailto(mail)} oder siehe [Schreiben und melden](#contact)` : `${source.issues ? 'Über GitHub: siehe' : 'Siehe'} [Schreiben und melden](#contact)`]
					]
				},
				...(held && !complete
					? [{ p: 'Der Hoster kennt die Adresse und die Telefonnummer des Herausgebers, wie es das französische Recht für Personen vorsieht, die nicht beruflich veröffentlichen („loi pour la confiance dans l’économie numérique“, Gesetz vom 21. Juni 2004, Artikel 1-1, II).' }]
					: [])
			]
		: [
				{
					p: `Diese Website wird von einer Privatperson veröffentlicht, nicht im Rahmen einer beruflichen Tätigkeit. Sie bleibt anonym, wie es das französische Recht erlaubt („loi pour la confiance dans l’économie numérique“, Gesetz vom 21. Juni 2004, Artikel 1-1, II).${held ? ' Der Hoster kennt ihre Identität und ihre Kontaktdaten.' : ''}`
				}
			];

	return {
		title: 'Impressum und Datenschutz',
		seoTitle: 'Impressum und Datenschutz',
		description: `Wer die Website von ${NAME} herausgibt, wer sie hostet, was mit deinen Daten geschieht, die Lizenz des Codes, die genannten Marken und wie du dem Projekt schreibst.`,
		lead: 'Wer diese Website herausgibt, wer sie hostet und was aus deinem Besuch wird. Danach die Lizenz, die Marken, die Gewährleistung und wie du dem Projekt schreibst.',
		home: 'Startseite',
		onThisPage: 'Auf dieser Seite',
		updated: 'Zuletzt aktualisiert: {date}.',
		languages: 'Diese Seite ist auf Französisch verfasst und in andere Sprachen übersetzt. Bei Abweichungen ist der französische Text maßgeblich.',
		sections: [
			{
				id: 'publisher',
				title: 'Der Herausgeber',
				blocks: [...identity, { p: `Die Website stellt ${NAME} vor, eine kostenlose Open-Source-Anwendung. Sie verkauft nichts und zeigt keine Werbung.` }]
			},
			{
				id: 'host',
				title: 'Der Hoster',
				blocks: [
					{ p: 'GitHub hostet die Seiten, die Paketquellen und die Dateien zum Herunterladen.' },
					{
						facts: [
							['Hoster', HOST.name],
							['Adresse', `${HOST.street}, USA`],
							['Telefon', 'GitHub gibt an, keinen telefonischen Support anzubieten'],
							['Kontakt', `[support.github.com](${HOST.support})`]
						]
					}
				]
			},
			{
				id: 'data',
				title: 'Deine personenbezogenen Daten',
				blocks: [
					{ p: 'Die Website verlangt nichts von dir und verfolgt dich nicht: kein Konto, kein Formular, kein Cookie, keine Reichweitenmessung. Ihre Seiten laden nichts von einem anderen Dienst nach.' },
					{
						p: 'Eine Spur bleibt, die des Hosters. GitHub speichert die IP-Adresse jedes Besuchers für die Sicherheit seines Dienstes, ob du dort ein Konto hast oder nicht. Die Paketquellen liegen unter derselben Adresse: Dein Paketmanager hinterlässt dort dieselbe Spur, wenn er nach einem Update sucht. Der Herausgeber der Website hat keinen Zugriff auf diese Protokolle und sieht nur Summen, etwa wie oft eine Datei heruntergeladen wurde.'
					},
					{
						facts: [
							['Verantwortlicher', `GitHub, Inc. (USA) oder GitHub B.V. (Prins Bernhardplein 200, 1097 JB Amsterdam, Niederlande), laut seiner [Datenschutzerklärung](${HOST.privacy})`],
							['Daten', 'Die IP-Adresse und die technischen Angaben, die dein Browser mitschickt'],
							['Zweck', 'Die Sicherheit des Dienstes'],
							['Rechtsgrundlage', 'Das berechtigte Interesse von GitHub, seinen Dienst zu schützen'],
							['Empfänger', 'GitHub und seine Auftragsverarbeiter'],
							['Dauer', 'GitHub nennt für diese Protokolle keine genaue Dauer'],
							['Außerhalb Europas', 'Möglich ist eine Übermittlung in die USA, auf Grundlage des Data Privacy Framework, dessen Einhaltung GitHub erklärt, oder der Standardvertragsklauseln der Europäischen Kommission'],
							['Deine Rechte', `Auskunft, Berichtigung, Löschung, Einschränkung und Widerspruch. Für diese Protokolle geht die Anfrage an GitHub, das die Daten speichert: privacy@github.com. Für alles, was du dem Projekt schreibst, geht sie an den Herausgeber: siehe [Schreiben und melden](#contact).`]
						]
					},
					{ p: 'Wenn dir die Antwort nicht genügt, kannst du dich bei der [CNIL](https://www.cnil.fr/en/plaintes) beschweren, der französischen Datenschutzbehörde (Commission nationale de l’informatique et des libertés), oder bei der Behörde deines Landes.' },
					{
						p: `Was du dem Projekt ${mail ? `per E-Mail schreibst, bleibt zwischen dir und dem Herausgeber, der es nutzt, um dir zu antworten und die Anwendung zu verbessern, aus seinem berechtigten Interesse, das Projekt am Leben zu halten. Wenn du es einsehen, berichtigen oder löschen lassen oder dieser Nutzung widersprechen willst, schreib an ${mailto(mail)}. Ein Konto brauchst du dafür nicht.` : 'schreibst, wird genutzt, um dir zu antworten und die Anwendung zu verbessern, im berechtigten Interesse des Herausgebers, das Projekt am Leben zu halten.'}${source.issues ? ' Was du auf GitHub schreibst, ist öffentlich und steht unter dem Namen deines Kontos; du kannst deine Nachrichten bearbeiten oder verlangen, dass eine entfernt wird.' : ''}`
					},
					{ p: 'Die Anwendung arbeitet auf deinem Computer. Sie schickt dem Herausgeber weder Nutzungsstatistiken noch Fehlerberichte.' },
					{ p: 'Die Anwendung nimmt nur dann Kontakt zur Website auf, wenn du es verlangst: Die Schaltfläche „Nach einer neuen Version suchen“ tut es einmal, und der Schalter „Einmal am Tag nachsehen“, der aus ist, bis du ihn einschaltest, tut es höchstens einmal am Tag, solange die Anwendung läuft. Eine Suche ist eine gewöhnliche Anfrage an openstentor.baptgosse.eu nach der Datei `version.json`, die die neueste Version nennt. Sie trägt den Namen OpenStentor und sonst nichts: keine Version, kein System, keine Kennung. Wie jeder Besuch der Website hinterlässt sie die oben beschriebene Spur des Hosters, deine IP-Adresse in den Protokollen von GitHub. Nichts wird heruntergeladen oder installiert.' }
				]
			},
			{
				id: 'browser',
				title: 'Was in deinem Browser bleibt',
				blocks: [
					{ p: 'Die Website verwendet keine Cookies. Sie legt drei Dinge in deinem Browser ab, die ihn nie verlassen und mit denen man dich nicht wiedererkennen kann. Sie dienen nur dem, was du selbst auslöst: Das Gesetz verlangt deshalb keine Einwilligung, und es erscheint kein Banner.' },
					{
						ul: [
							'**Die gewählte Sprache**, wenn du im Menü eine Sprache auswählst. Sie bleibt, bis du die Daten der Website in deinem Browser löschst (`site-language`, im lokalen Speicher).',
							'**Das gewählte Farbschema**, wenn du im Menü System, hell oder dunkel auswählst. Es bleibt ebenso lange (`site-theme`, im lokalen Speicher).',
							'**Deine Position auf den Seiten**, damit du sie beim Zurückgehen wiederfindest. Sie verschwindet mit dem Tab (Schlüssel `sveltekit`, im Sitzungsspeicher).'
						]
					}
				]
			},
			{
				id: 'reply',
				title: 'Recht auf Gegendarstellung',
				blocks: [
					{
						p: `Wenn diese Website dich nennt oder erkennbar auf dich hinweist, kannst du dort kostenlos darauf antworten. Stell die Anfrage innerhalb von drei Monaten nach der Veröffentlichung, ${named ? `indem du dem Verantwortlichen für den Inhalt ${mail ? `unter ${mailto(mail)} schreibst` : 'schreibst, wie unter [Schreiben und melden](#contact) beschrieben'}` : `indem du [dem Hoster](${HOST.support}) schreibst, der die Anfrage an den Herausgeber weitergibt`}.`
					}
				]
			},
			{
				id: 'licence',
				title: 'Die Lizenz, der Name und das Logo',
				blocks: [
					{
						p: `Der Code von ${NAME} und dieser Website ist freie Software unter der [Mozilla Public License 2.0](${source.file('LICENSE') ?? LICENCE_URL}). Du darfst ihn nutzen, untersuchen, ändern und weitergeben. Wenn du Dateien weitergibst, die du geändert hast, bleiben sie unter dieser Lizenz.`
					},
					{
						p: `Der Name ${NAME}, das Logo, die Zeichnung der fünfzig Balken und das Motto fallen nicht unter diese Lizenz: Alle Rechte vorbehalten. Du darfst die Anwendung so weitergeben, wie sie veröffentlicht ist, sie für eine Distribution paketieren und darüber schreiben. Eine geänderte Version erhält einen anderen Namen und ein anderes Logo. ${source.file('TRADEMARKS.md') ? `[Was erlaubt ist, im Einzelnen](${source.file('TRADEMARKS.md')}).` : 'Die Einzelheiten dazu, was erlaubt ist, werden mit dem Quellcode veröffentlicht.'}`
					}
				]
			},
			{
				id: 'rode',
				title: 'RØDE und RØDECaster',
				blocks: [
					{ p: WORDS.independence },
					{ p: '**Die Konsole und ihr Display.** Die RØDECaster Pro II und die RØDECaster Duo werden von RØDE entworfen und gebaut. OpenStentor zeichnet sie, ohne Logo, damit man das RØDE-Gerät wiedererkennt, das man steuert. Das gezeigte Display ist nicht das von RØDE: Das Projekt hat sein eigenes gestaltet. Die Lizenz von OpenStentor gibt kein Recht am Aussehen dieser Geräte.' },
					{ p: '**Mit der Konsole sprechen.** Wir wollten unsere eigene Konsole unter Linux benutzen. Wir haben untersucht, wie sie kommuniziert, einzig zu dem Zweck, Software zu schreiben, die mit ihr kompatibel ist.' },
					{ p: '**Was das Projekt enthält.** OpenStentor enthält weder Code noch Bilder noch Töne aus der Anwendung von RØDE. Die Namen und Werte, die die Konsole zur Kommunikation benutzt, sind enthalten, denn sie versteht keine anderen.' },
					{ p: `**Bist du hier Rechteinhaber?** ${mail ? `Schreib an ${mailto(mail)}` : 'Schreib dem Projekt ([Schreiben und melden](#contact))'} und sag, um welche Seite oder welche Datei es geht. Wir antworten dir und entfernen, was entfernt werden muss.` }
				]
			},
			{
				id: 'components',
				title: 'Die verwendete Software und Schrift',
				blocks: [
					{ p: 'Die Seiten enthalten three.js, Svelte, SvelteKit, devalue und clsx unter der MIT-Lizenz sowie die Schrift Radio Canada unter der SIL Open Font License 1.1. Dank an ihre Urheber. [Den Text dieser Lizenzen lesen](licences).' }
				]
			},
			{
				id: 'limits',
				title: 'Gewährleistung und Haftung',
				blocks: [
					{ p: `${NAME} wird unentgeltlich und so, wie es ist, bereitgestellt, ohne jede Gewährleistung, gemäß den Abschnitten 6 und 7 der Mozilla-Lizenz.` },
					{
						p: 'Die Anwendung steuert ein Gerät, das jemand anderes herstellt. Sie ist noch jung, einige Funktionen sind noch nicht an einer echten Konsole ausprobiert, und ein Update der Konsole kann ändern, was funktioniert. Sichere vor einer wichtigen Aufnahme deine Einstellungen und mach eine Probe. Die [Liste der Funktionen](features) sagt, wo jeder Punkt steht, und die Anleitung erklärt, [wie du verhinderst, dass die Konsole einfriert](guide:linux#freeze).'
					},
					{ p: 'Die Seiten dieser Website können Fehler enthalten, die korrigiert werden, sobald sie bekannt sind. Links auf andere Websites führen zu Seiten, die der Herausgeber nicht kontrolliert.' },
					{ p: 'Nichts auf dieser Seite schränkt die Rechte ein, die dir das Gesetz gibt, oder die Haftung, die der Herausgeber nicht ausschließen kann, insbesondere bei Vorsatz, grober Fahrlässigkeit und Körperschäden.' }
				]
			},
			{
				id: 'contact',
				title: 'Schreiben und melden',
				blocks: [
					{
						ul: [
							...(mail ? [`**Eine Frage, ein Fehler in der Anwendung oder auf einer Seite**: Schreib an ${mailto(mail)}. Ein Konto brauchst du dafür nicht.`] : []),
							...(source.issues
								? [`**Öffentlich**: [Eröffne ein Issue auf GitHub](${source.issues}). Dafür brauchst du ein Konto, und alle können es lesen: Schreib weder Passwörter noch persönliche Daten hinein.`]
								: mail
									? []
									: ['**Eine Frage, ein Fehler in der Anwendung oder auf einer Seite**: Die Kontaktadresse des Projekts wird hier stehen, bevor die Website online geht.']),
							...(mail
								? ['**Eine Sicherheitslücke oder ein privates Anliegen**: Schreib an dieselbe Adresse und nenne in der Betreffzeile keine Einzelheiten der Lücke.']
								: source.issues
									? ['**Eine Sicherheitslücke oder ein privates Anliegen**: Eröffne ein Issue, das nur sagt, dass du einen privaten Austausch möchtest, ohne Einzelheiten.']
									: []),
							`**Ein Inhalt, der dir rechtswidrig erscheint oder deine Rechte berührt**: Melde ihn ${mail ? 'an dieselbe Adresse' : source.issues ? 'auf dieselbe Weise' : 'dem Herausgeber'} oder [direkt dem Hoster](${HOST.abuse}).`
						]
					}
				]
			},
			{
				id: 'accessibility',
				title: 'Barrierefreiheit',
				blocks: [
					{
						p: `Die Website ist so gebaut, dass sie sich mit der Tastatur und mit einem Screenreader bedienen lässt. Sie verzichtet auf Animationen, wenn dein System das verlangt, und alle Seiten folgen dem hellen oder dunklen Farbschema deines Systems oder dem, das du im Menü wählst. Eine Prüfung gab es noch nicht: Wenn dich etwas aufhält, ${mail ? `schreib an ${mailto(mail)}` : '[sag es uns](#contact)'}. Das wird wie ein Fehler der Software behandelt.`
					}
				]
			}
		]
	};
};

export const LEGAL: LegalCopy = { slug: 'legal', write };
