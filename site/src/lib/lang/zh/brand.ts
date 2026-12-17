import { NAME } from '#lib/brand.ts';
import type { BrandCopy } from '../types.ts';

export const BRAND: BrandCopy = {
	title: `${NAME} 标志与品牌素材`,
	description: `${NAME} 的标志是怎么画出来的：从第一张草图，到五十根线条组成的“声音”。全部文件都可以下载：SVG、PNG、配色和品牌规范。`,
	heading: '标志与\n品牌素材',
	lead: `标志是一个旋钮，周围环绕着声音线条。在调音台上，你转动旋钮就能听到效果，${NAME} 让你在电脑上也能这样做。`,
	kit: '下载全套素材',
	choose: '只选一个文件',
	steps: {
		knob: {
			title: '第一稿',
			text: '那是一个带白色指针的黑色旋钮，外面的圆环在指针指向的地方留着开口。之后每一稿都保留了这个开口，提醒大家代码是开放的。'
		},
		colours: {
			title: '音效垫的颜色',
			text: '另一张草图画了八个音效垫，每个一种颜色。旋钮用上了这些颜色，圆环也被切成了几段。'
		},
		sound: {
			title: '声音线条',
			text: '还有一圈代表声音的线条，中间是空的。后来把旋钮放在中间，线条取代了它的圆环。'
		},
		bars: {
			title: '十三根线条',
			text: '这个图案试过十五根、十三根和十一根线条，最后留下了十三根的版本。线条用的是音效垫的颜色。最长的一根是最短的两倍，开口跟着指针走，朝右上方 45°。'
		},
		voice: {
			title: '“声音”',
			text: '这是把圆环展开后的样子，共五十根线条。这个数字来自《伊利亚特》：希腊人的传令官斯滕托耳喊起来，声音抵得上五十个人。软件以他命名，前面加上 Open，是因为代码开放，人人都可以参与。'
		}
	},
	aside: {
		title: '其他想法',
		text: '它们画在白底和黑底上，也画得很小，只有浏览器标签页图标那么大。这里有其中六个，旁边是最后选定的那个。',
		kept: '一个旋钮和十三根线条',
		names: {
			onAir: '正在直播',
			capOnChannels: '推子和它的通道',
			threeFaders: '三个推子',
			padOnAir: '音效垫在直播',
			padsAndKnob: '八个音效垫围着一个旋钮',
			lamps: '旋钮和它的电平灯'
		}
	},
	colours: {
		title: '颜色',
		lead: '白色、浅灰和墨色占了画面的十分之九。鲜艳的颜色只用在会发声或亮起的东西上，以及可以点按的东西上。',
		text: '界面的第一版设计像很多深色音频软件：近乎全黑的背景、紫色强调色和圆角卡片，完全看不出是调音台。所以后来用通道的颜色取代了强调色，紫色现在只用在主按钮和链接上。',
		press: '点一下颜色，就能复制它的数值。',
		copied: '已复制 {value}',
		names: { paper: '纸白', mist: '雾灰', ink: '墨色', graphite: '石墨灰', violet: '紫色', blue: '蓝色', teal: '青绿', green: '绿色', sun: '日光黄', coral: '珊瑚红', raspberry: '树莓红' },
		roles: {
			ground: '底色',
			second: '第二底色',
			text: '文字，以及深色底',
			soft: '次要文字',
			action: '主按钮和链接',
			titles: '纸白上用于大标题，墨色上用于文字',
			shapes: '纸白上只用于图形，墨色上用于文字'
		}
	},
	typeface: {
		title: '字体',
		text: 'Radio Canada 是为一家公共广播机构的屏幕设计的。它的字形开阔，法语的重音符号齐全。因为数字宽度一致，时钟或电平变化时，文字不会晃动。',
		others: '它没有俄文和中文字形。在这两种语言的页面上，网站还会使用 Onest 和思源黑体（Noto Sans SC）。',
		licence: '它是自由字体，采用 [SIL 开放字体许可证](https://openfontlicense.org/)。可以从 [Google Fonts](https://fonts.google.com/specimen/Radio+Canada) 或[它的代码仓库](https://github.com/cbcrc/radiocanadafonts)获取。'
	},
	files: {
		title: '可下载的文件',
		text: 'SVG 文件放到多大都清晰，PNG 文件的背景是透明的。',
		light: '浅色底',
		dark: '深色底',
		everything: { name: '全套素材', use: 'SVG 和 PNG 格式的标志、配色，以及英文和法文的品牌规范。' },
		guidelines: { name: '品牌规范', fr: '法文', en: '英文' },
		tokens: '颜色、尺寸和时长，供你的代码使用',
		again: '再播放一次',
		items: {
			horizontal: { name: '横版标志', use: '首选版本，只要放得下名称就用它。' },
			stacked: { name: '竖版标志', use: '海报、贴纸、方形版面。' },
			mark: { name: '单独的图标', use: '应用图标、头像、网站图标。40 px 起。' },
			small: { name: '小尺寸图标', use: '40 px 以下另有一版：九根更粗的线条。' },
			oneColour: { name: '单色', use: '雕刻、印章、单色印刷。' },
			animated: { name: '动态图标', use: '应用或视频的开场，时长 1.2 s。' },
			voice: { name: '“声音”', use: '请完整使用，不要拉伸，线条保持这个顺序。它不能代替标志。' }
		}
	},
	rules: {
		title: '使用方法',
		space: { title: '留白', text: '每一边至少留出一个旋钮的半径。' },
		size: { title: '最小尺寸', text: '横版标志：宽 120 px 或 30 mm。图标：16 px 或 5 mm。' },
		name: { title: '名称', text: `${NAME}，一个词，两个大写字母。不写成“Open Stentor”“OPENSTENTOR”或“OS”。` },
		never: {
			title: '需要避免的做法',
			items: { recolour: '改变颜色', tilt: '倾斜', stretch: '拉伸', shadow: '加阴影', close: '把圆闭合', busy: '放在杂乱的底图上' }
		}
	},
	rights: {
		title: '你可以用它做什么',
		text: '代码是自由软件，采用 MPL 2.0 许可证。名称、标志、“声音”、标语和品牌规范不在这份许可证之内：它们属于作者，保留所有权利。tokens.css 和 tokens.json 这两个文件则适用代码的许可证。',
		may: {
			title: '无需询问',
			items: [
				`按这里发布的原样，连同名称和标志，免费使用和分享 ${NAME}。`,
				'为某个发行版或应用商店打包，并做打包所需的改动。',
				`写文章介绍它、教别人用它、展示它，并用普通文字说明你的作品“基于 ${NAME}”或“可与 ${NAME} 配合使用”。`
			]
		},
		ask: {
			title: '需要书面许可',
			items: [
				'用这个名称、容易与它混淆的名称，或这些标识发布修改过的版本。修改过的版本要有自己的名称、自己的图标和自己的应用标识符。',
				`用这个名称或这些标识出售 ${NAME}，或出售基于它的产品。`,
				'让人以为本项目支持或认可你的产品。'
			]
		},
		more: '阅读全文'
	}
};
