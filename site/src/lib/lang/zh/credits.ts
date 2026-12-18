import type { CreditsCopy } from '../types.ts';

export const CREDITS: CreditsCopy = {
	title: '本网站使用的第三方作品',
	description: '这些页面中包含的他人字体、程序库和图片，逐一列出它们的版本、作者、许可证和来源，并可下载全部声明的文本文件。',
	heading: '这些页面中他人的作品',
	lead: '这些页面包含他人选择分享的字体、程序库和图片。下面逐一列出，并附上各自的许可证。感谢它们的作者。',
	download: '下载文本文件',
	downloadText: '同样的声明合成一个文件，按它们的许可证要求保留。',
	kinds: { typeface: '字体', library: '程序库', picture: '图片' },
	uses: {
		radioCanada: '所有页面使用的字体。',
		onest: '俄语页面的西里尔字母。',
		notoSansSC: '中文页面的汉字，只保留页面用到的字。',
		three: '在首页以三维方式画出调音台。',
		svelte: '构建页面，并让页面响应操作。',
		kit: '把页面组成网站：地址、链接和加载。',
		devalue: '把每个页面的数据从构建传到浏览器。',
		clsx: '为 Svelte 拼接元素的样式名称。',
		twemoji: '语言菜单中的旗帜。'
	},
	version: '版本',
	author: '作者',
	licence: '许可证',
	source: '来源',
	read: '阅读许可证',
	app: '应用程序在它自己的列表中感谢它所依靠的项目：'
};
