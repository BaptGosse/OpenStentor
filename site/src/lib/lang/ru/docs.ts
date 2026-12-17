import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DocsCopy } from '../types.ts';

export const DOCS: DocsCopy = {
	title: `Справка ${NAME}: руководства, установка и автоматизация`,
	description: `Руководства по ${COMPATIBLE} в Linux, установка и использование ${NAME}, поддерживаемые системы и автоматизация с помощью скриптов.`,
	heading: 'Справка',
	guides: 'Руководства',
	using: 'Установка и работа',
	pages: {
		install: {
			description: `Установка ${NAME} в Linux: пакет для Fedora, Debian или Arch, AppImage, Flatpak или Nix, затем настройка, которая защищает консоль от зависания.`,
			summary: 'Пакеты, репозитории и файлы для каждой системы, доступ к консоли и защита от зависания.'
		},
		automation: {
			description: `Управление ${COMPATIBLE} из скриптов через ${NAME}: командная строка, локальный сокет, WebSocket, OSC и MIDI, примеры для shell, Python, OBS и Stream Deck.`,
			summary: 'Командная строка, локальный сокет, WebSocket, OSC и MIDI, с примерами для shell, Python, OBS и Stream Deck.'
		},
		platforms: {
			description: `Для каких систем и процессоров собирается ${NAME}, чем отличаются Linux, Windows, macOS и BSD и что уже проверено на настоящей консоли.`,
			summary: 'Системы и процессоры, для которых он собирается, чем они отличаются и что проверено на настоящей консоли.'
		}
	},
	search: 'Искать в справке',
	navigation: 'Справка',
	onThisPage: 'На этой странице',
	table: 'Таблица',
	soon: `${NAME} ещё не вышел. Эта страница написана для его первой версии: файлы, команды и репозитории, которые в ней названы, до этого не работают.`,
	repository: '{file} в репозитории',
	results: {
		title: 'Поиск',
		found: { one: '{count} раздел по запросу «{query}»', few: '{count} раздела по запросу «{query}»', many: '{count} разделов по запросу «{query}»', other: '{count} раздела по запросу «{query}»' },
		none: 'Ничего не найдено по запросу «{query}».',
		failed: 'Не удалось загрузить поисковый индекс. Введите запрос ещё раз.',
		in: 'в {page}'
	}
};
