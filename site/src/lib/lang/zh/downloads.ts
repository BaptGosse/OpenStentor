import { NAME } from '#lib/brand.ts';
import type { DownloadsPage } from '../types.ts';

export const DOWNLOADS: DownloadsPage = {
	title: `${NAME} 下载：Linux 版`,
	description: `免费开源的 ${NAME}，为各个 Linux 发行版和处理器提供安装包，并附校验值。Windows 和 macOS 版还没有连接调音台试用过。`,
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
