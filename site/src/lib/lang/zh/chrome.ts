import { NAME } from '#lib/brand.ts';
import type { Chrome } from '../types.ts';

export const CHROME: Chrome = {
	features: '功能',
	tour: '导览',
	docs: '帮助',
	guides: '指南',
	linux: '在 Linux 上使用 RØDECaster Pro II',
	tests: '测试',
	download: '下载',
	main: '主导航',
	more: '页脚',
	motto: ['响亮，清晰', '像风一样自由'],
	sourceSoon: '源代码将随第一个版本一起发布。',
	story: '在《伊利亚特》里，斯滕托耳喊起来抵得上五十个人，所以这个图案有五十根线条。',
	brandStory: '标志的由来',
	brand: '标志与品牌素材',
	skip: '跳到正文',
	legal: `${NAME} 是独立项目，与 RØDE Microphones 没有任何关联或隶属关系，未获得其认可，也不由其提供支持。RØDE 和 RØDECaster 是其所有者的商标。本站展示的调音台是 RØDE 设计和制造的 RØDECaster Pro II。`,
	licence: ['自由软件，采用', 'Mozilla 公共许可证 2.0'],
	reserved: '名称和标志保留所有权利。',
	source: '源代码',
	thirdParty: '第三方作品',
	licencePage: '许可证',
	footer: { app: '软件', docs: '文档', project: '项目', legal: '法律信息' },
	language: '语言',
	languages: '全部语言',
	theme: '主题',
	themes: { system: '系统', light: '浅色', dark: '深色' },
	breadcrumb: '路径导航',
	legalNotice: '法律声明',
	english: '英文',
	social: `${NAME}，面向 RØDECaster Pro II 的独立软件，这是 RØDE 设计和制造的调音台。`,
	byline: '适用于 RØDE 的 RØDECaster Pro II。独立项目。',
	errors: {
		missing: {
			title: '这个页面不存在',
			seo: '找不到页面',
			text: '文档更新时，它的地址可能变了。可以去[帮助文档](docs)里找找，或者从[首页](home)重新开始。'
		},
		failed: '这个页面无法显示',
		home: '回到首页'
	}
};
