import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { FeaturesCopy } from '../types.ts';

export const FEATURES: FeaturesCopy = {
	title: `${NAME} 功能一览：${COMPATIBLE}`,
	description: `${COMPATIBLE} 的功能：${NAME} 在 Linux 上现在能做什么，哪些还在测试，哪些只能在调音台上完成。`,
	heading: '功能',
	lead: `先看应用里的几个页面，再看调音台的完整功能列表，以及 ${NAME} 已经覆盖了多少。“模拟器”表示这项功能在内置的模拟调音台上能用，还没有在真机上确认。“仅限调音台”表示这件事用不着电脑。`,
	looks: {
		pads: {
			title: '音效垫的声音',
			text: '你可以裁掉静音，在开头或结尾加淡入淡出，调整增益，并选择按下去会发生什么。音效垫的排布和调音台上一样，颜色也一样。',
			alt: '“音效垫”页面：一组八个彩色音效垫，以及声音“Applause”，带有裁剪和淡入淡出手柄、增益和按下后的动作。'
		},
		mixes: {
			title: '每个输出一个混音',
			text: '选一副耳机、音箱或一路通话，再调高或调低那里听到的声音。推子帽只是空心轮廓时，这个声源跟随它的推子；变成白色时，它在这个混音里有单独的电平。',
			alt: '“混音”页面：顶部是耳机、音箱和通话，下面是第一副耳机能听到的各个音源，每个音源一个推子。'
		},
		recordings: {
			title: '录音',
			text: '调音台录音时，屏幕上用大号字显示时间，还有存储卡剩余的可录小时数。旁边是录音列表：勾选想要的录音，复制到电脑上。',
			alt: '调音台正在录音时的“录音”页面：红色圆环里是时间，下面是停止和标记按钮，旁边是存储卡上的录音列表。'
		},
		cuts: {
			title: '剪辑录音',
			text: '回放你的副本，剪掉开头、结尾或中间一段，再按播客平台要求的音量导出。剪辑只作用于导出的文件，所以完整的副本会保留下来。',
			alt: '在“录音”页面打开的一期节目：彩色波形上有标记、已经剪掉的片段，以及即将剪掉的一段。'
		},
		computer: {
			title: '每个应用一个推子',
			text: '把音乐或游戏拖到你想要的推子上。每个应用还会保留自己的音量。需要装有 PipeWire 的 Linux。',
			alt: '“电脑”页面：每个推子一个通道条，上面是在那里播放的应用和各自的音量。'
		},
		shows: {
			title: '已保存的 Show',
			text: '每个 Show 都会画成调音台的样子，推子在原位，音效垫带着颜色。恢复之前，可以先和当前设置对比。',
			alt: 'Shows 页面：两个已保存的 Show，以及调音台按“Solo”设好之后的示意图。'
		}
	},
	today: '现在能用的',
	point: '完整列表',
	state: '状态',
	all: '全部',
	states: { available: '可用', partial: '部分可用', planned: '计划中', 'out-of-scope': '不在范围内', 'console-only': '仅限调音台' },
	search: '搜索功能',
	shown: { other: '显示 {count} 项功能' },
	feature: '功能',
	stateIn: `在 ${NAME} 中的状态`,
	notes: '备注',
	simulator: '模拟器',
	where: {
		console: '仅限调音台',
		app: '仅限官方应用',
		both: '调音台和官方应用都有',
		none: '官方工具中没有',
		tree: '仅在调音台状态中',
		article: '帮助文章'
	},
	since: {
		launch: '自发布起',
		firmware: '自固件 {version} 起',
		app: '自应用 {version} 起',
		duo: '自 Duo 发布起',
		beta: '测试版',
		persistent: '持久保存',
		moreControl: '自 {version} 起可控制更多',
		final: '{version} 中定稿'
	},
	nothing: '没有符合的功能。删掉一个词，或者选“全部”。',
	leftOut: '有意不做的'
};
