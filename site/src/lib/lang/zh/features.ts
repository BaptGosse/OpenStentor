import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { FeaturesCopy } from '../types.ts';

export const FEATURES: FeaturesCopy = {
	title: `${NAME} 功能一览：${COMPATIBLE}`,
	description: `${COMPATIBLE} 的每一项功能：${NAME} 现在能做什么，哪些目前只在测试中能用，哪些只能在调音台上完成。`,
	heading: '功能',
	lead: `调音台能做什么，以及 ${NAME} 在每一项上做到哪一步。“模拟器”表示这项功能在内置的模拟调音台上能用，还没有在真机上确认。“仅限调音台”表示这件事用不着电脑。`,
	looks: {
		pads: {
			title: '每个声音都由你来塑造。',
			text: '裁掉静音，设置淡入淡出，再决定按下去会发生什么。音效垫就在手指习惯的位置，颜色和调音台上的一致。',
			alt: '“音效垫”页面：一组八个彩色音效垫，以及声音“Applause”，带有裁剪和淡入淡出手柄、增益和按下后的动作。'
		},
		mixes: {
			title: '问问他们想听什么。',
			text: '先选一个输出，再设置它的混音。空心的推子帽跟随主推子，白色的有自己的电平，只给这双耳朵听。',
			alt: '“混音”页面：顶部是耳机、音箱和通话，下面是第一副耳机能听到的各个音源，每个音源一个推子。'
		},
		recordings: {
			title: '一眼看出正在录音。',
			text: '大号的时间显示在逐秒转动的圆环里，还能看到存储卡剩下多少小时可录。勾选想要的录音，复制到电脑上。',
			alt: '调音台正在录音时的“录音”页面：红色圆环里是时间，下面是停止和标记按钮，旁边是存储卡上的录音列表。'
		},
		cuts: {
			title: '把出错的地方剪掉。',
			text: '回放你的副本，剪掉开头、结尾或中间一段，再按播客要求的音量导出。副本本身始终不变。',
			alt: '在“录音”页面打开的一期节目：彩色波形上有标记、已经剪掉的片段，以及即将剪掉的一段。'
		},
		computer: {
			title: '每个应用，各占一个推子。',
			text: '把音乐、游戏或通话拖到你想要的推子上，每个应用保留自己的音量。适用于装有 PipeWire 的 Linux。',
			alt: '“电脑”页面：每个推子一个通道条，上面是在那里播放的应用和各自的音量。'
		},
		shows: {
			title: '恢复 Show 之前，先看一眼。',
			text: '每个 Show 都会画出调音台设好之后的样子。先和现在的设置对比，再决定是否恢复。',
			alt: 'Shows 页面：两个已保存的 Show，以及调音台按“Solo”设好之后的示意图。'
		}
	},
	today: '现在能用的',
	point: '逐项查看',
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
