import { NAME } from '#lib/brand.ts';
import type { DownloadsPage } from '../types.ts';

export const DOWNLOADS: DownloadsPage = {
	title: `Скачать ${NAME} для Linux`,
	description: `Скачайте ${NAME}, бесплатное приложение с открытым кодом, для своего дистрибутива Linux и процессора, с контрольными суммами. Windows и macOS ни разу не проверялись на настоящей машине.`,
	every: 'Все файлы',
	released: 'Версия {version}, выпущена {date}.',
	notes: 'Примечания к выпуску',
	file: 'Файл',
	size: 'Размер',
	groups: {
		rpm: 'Fedora и другие дистрибутивы на RPM',
		deb: 'Debian, Ubuntu и производные',
		any: 'Любой дистрибутив Linux',
		windows: 'Windows',
		macos: 'macOS',
		source: 'Исходный код и архивы',
		other: 'Другие файлы'
	}
};
