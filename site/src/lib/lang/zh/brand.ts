import { NAME } from '#lib/brand.ts';
import type { BrandCopy } from '../types.ts';

export const BRAND: BrandCopy = {
	title: `${NAME} 标志与品牌素材`,
	description: `${NAME} 的标志是怎么画出来的：从第一张草图，到五十根线条组成的“声音”。全部文件都可以下载：SVG、PNG、配色和品牌规范。`,
	heading: '一个旋钮，\n和它的声音。',
	lead: `${NAME} 把一整张调音台交到每个人手里。标志画的就是这个动作：转动旋钮，声音随之回应。`,
	kit: '下载全套素材',
	choose: '只选一个文件',
	steps: {
		knob: {
			title: '先有一个旋钮。',
			text: '黑色的旋钮，白色的指针，外面一圈圆环，在指针指向的地方留出开口。后来的每一稿都保留了这个开口。圆从不闭合，代码也一样。'
		},
		colours: {
			title: '再有音效垫的颜色。',
			text: '另一张草图画了八个音效垫，每个一种颜色。旋钮借来了这些颜色，圆环也被切成了几段。'
		},
		sound: {
			title: '然后是声音。',
			text: '旁边还有一圈线条，只画声音，中间什么都没有。两个想法合成了一个：旋钮在中间，声音在四周回应它。'
		},
		bars: {
			title: '十五根，十三根，还是十一根？',
			text: '这个图案试过十五根、十三根和十一根线条，最后留下十三根，用的是音效垫的颜色。最长的是最短的两倍，开口跟着指针走：45°，朝右上方。'
		},
		voice: {
			title: '现在，把圆环展开。',
			text: '“声音”就出现了。在《伊利亚特》里，斯滕托耳是希腊人的传令官，嗓门抵得上五十个人：五十根线条，一个声音。Open 说的是另一半：代码是开放的，人人都可以参与。'
		}
	},
	aside: {
		title: '留在纸上的草图。',
		text: '当时还画过别的想法，画在白底上、黑底上，也画成浏览器标签页图标那么小。这里有其中六个，旁边是留下来的那一个。',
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
		title: '颜色就是声音。',
		lead: '白色、浅灰和墨色占了画面的十分之九。只有当什么东西发声、亮起或被触碰时，颜色才会出现。',
		text: '界面的第一个方案和所有深色音频软件一样：近乎全黑的背景，一抹紫色，圆角卡片。它看不出半点调音台的样子。后来，通道的颜色取代了那抹紫色，紫色现在只留给主按钮和链接。',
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
		title: '来自电台的字体。',
		text: 'Radio Canada 是为一家公共广播机构的屏幕设计的。它的字形开阔，法语的重音符号一应俱全，数字宽度一致：计时和电平变化时，画面不会抖动。',
		others: '它没有俄文和中文字形：在这些页面上，网站分别搭配 Onest 和思源黑体（Noto Sans SC）。',
		licence: '它是自由字体，采用 [SIL 开放字体许可证](https://openfontlicense.org/)。可以从 [Google Fonts](https://fonts.google.com/specimen/Radio+Canada) 或[它的代码仓库](https://github.com/cbcrc/radiocanadafonts)获取。'
	},
	files: {
		title: '需要什么，就拿什么。',
		text: 'SVG 放到多大都清晰。PNG 的背景是透明的。',
		light: '浅色底',
		dark: '深色底',
		everything: { name: '全套素材', use: 'SVG 和 PNG 格式的标志、配色，以及英文和法文的品牌规范。' },
		guidelines: { name: '品牌规范', fr: '法文', en: '英文' },
		tokens: '颜色、尺寸和时长，供你的代码使用',
		again: '再转一次',
		items: {
			horizontal: { name: '横版标志', use: '首选版本：只要放得下，图标和名称就放在一起。' },
			stacked: { name: '竖版标志', use: '海报、贴纸、方形版面。' },
			mark: { name: '单独的图标', use: '应用图标、头像、网站图标。40 px 起。' },
			small: { name: '小尺寸图标', use: '40 px 以下另有一版：九根更粗的线条。' },
			oneColour: { name: '单色', use: '雕刻、印章、单色印刷。' },
			animated: { name: '动态图标', use: '应用或视频的开场，时长 1.2 s。' },
			voice: { name: '“声音”', use: '始终完整，始终保持这个顺序，从不拉伸，也从不代替标志。' }
		}
	},
	rules: {
		title: '留一点空间。',
		space: { title: '留白', text: '每一边至少留出一个旋钮的半径。' },
		size: { title: '最小尺寸', text: '横版标志：宽 120 px 或 30 mm。图标：16 px 或 5 mm。' },
		name: { title: '名称', text: `${NAME}，一个词，两个大写字母。不写成“Open Stentor”“OPENSTENTOR”或“OS”。` },
		never: {
			title: '这些事不要做。',
			items: { recolour: '改变颜色', tilt: '倾斜', stretch: '拉伸', shadow: '加阴影', close: '把圆闭合', busy: '放在杂乱的底图上' }
		}
	},
	rights: {
		title: '你可以用它做什么。',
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
