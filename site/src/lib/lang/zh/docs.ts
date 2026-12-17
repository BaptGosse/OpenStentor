import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DocsCopy } from '../types.ts';

export const DOCS: DocsCopy = {
	title: `${NAME} 帮助：指南、安装与自动化`,
	description: `${COMPATIBLE} 在 Linux 上的使用指南，${NAME} 的安装与使用，支持的系统，以及用脚本实现自动化。`,
	heading: '帮助',
	guides: '指南',
	using: '安装与使用',
	pages: {
		install: {
			description: `在 Linux 上安装 ${NAME}：Fedora、Debian 或 Arch 的软件包，AppImage、Flatpak 或 Nix，以及防止调音台卡死的设置。`,
			summary: '各系统的软件包、软件源和文件，访问调音台的权限，以及卡死保护。'
		},
		automation: {
			description: `用脚本通过 ${NAME} 控制 ${COMPATIBLE}：命令行、本地套接字、WebSocket、OSC 和 MIDI，附 shell、Python、OBS 和 Stream Deck 示例。`,
			summary: '命令行、本地套接字、WebSocket、OSC 和 MIDI，附 shell、Python、OBS 和 Stream Deck 示例。'
		},
		platforms: {
			description: `${NAME} 为哪些系统和处理器构建，Linux、Windows、macOS 和 BSD 上有何不同，以及目前在真实调音台上试过哪些。`,
			summary: '构建所针对的系统和处理器，它们之间的差异，以及在真实调音台上试过的内容。'
		}
	},
	search: '搜索帮助',
	navigation: '帮助',
	onThisPage: '本页内容',
	table: '表格',
	soon: `${NAME} 尚未发布。本页为首个版本而写：页中提到的文件、命令和软件源在此之前都无法使用。`,
	repository: '仓库中的 {file}',
	results: {
		title: '搜索',
		found: { other: '“{query}”共有 {count} 个相关章节' },
		none: '没有内容包含“{query}”。',
		failed: '无法加载搜索索引。请重新输入再试一次。',
		in: '位于{page}'
	}
};
