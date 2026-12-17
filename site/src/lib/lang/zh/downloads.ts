import { NAME } from '#lib/brand.ts';
import type { DownloadsPage } from '../types.ts';

export const DOWNLOADS: DownloadsPage = {
	title: `${NAME} 下载：Linux 版`,
	description: `在 Fedora、Debian、Ubuntu、Arch 或其他 Linux 发行版上免费下载 ${NAME}，也可以从源代码编译。Windows 和 macOS 版本仍在测试。`,
	every: '全部文件',
	released: '版本 {version}，发布于 {date}。',
	notes: '更新说明',
	file: '文件',
	size: '大小',
	groups: {
		rpm: 'Fedora 和其他 RPM 系发行版',
		deb: 'Debian、Ubuntu 及其衍生版',
		any: '任意 Linux 发行版',
		windows: 'Windows',
		macos: 'macOS',
		bsd: 'BSD',
		source: '源代码和压缩包',
		other: '其他文件'
	}
};
