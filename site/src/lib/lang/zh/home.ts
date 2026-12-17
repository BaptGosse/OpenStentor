import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DownloadCopy, HomeCopy } from '../types.ts';


export const COPY: HomeCopy = {
	title: `${NAME}：${COMPATIBLE} 开源控制软件`,
	description: `免费开源的应用，在 Linux 上控制 ${COMPATIBLE}：推子、混音、音效垫、录音和 Show。Windows 和 macOS 版还没有连接调音台试用过。`,
	note: '独立项目，与 RØDE 没有关联。',
	pictured: `RØDE 的 ${COMPATIBLE}`,
	plain: `${NAME} 是一款免费开源的应用，用来控制你的 ${COMPATIBLE}。`,
	console: '模拟调音台',
	screen: `${NAME} 里一个通道的页面：中间是调到 39 dB 的大号增益旋钮，外圈显示人声的电平，下面是输入源、麦克风和人声预设。`,
	film: { skip: '跳过动画', again: '再看一遍' },
	controls: { record: '录音', fader: '推子 {number}', pad: '音效垫 {number}，{name}' },
	scenes: {
		opening: { above: '为你的调音台写的自由软件', title: '有声，\n有色。', text: '' },
		voice: {
			above: '麦克风',
			title: '放开嗓子说。',
			text: `选好麦克风，开口说话，${NAME} 会告诉你增益该调多少。幻象电源、滤波器和压缩器就在旁边，名字和调音台上的一样。`
		},
		faders: {
			above: '推子',
			title: '手到，屏到。',
			text: '在调音台上推动推子，屏幕上的推子跟着动；在屏幕上推，声音也跟着变。九个通道都在，包括手够不到的那三个。'
		},
		mixes: {
			above: '混音',
			title: '各听各的。',
			text: '四副耳机、音箱、直播、通话：每个输出都有自己的混音。别把嘉宾自己的声音再送回给他，回声也就没了。'
		},
		pads: {
			above: '六十四个音效垫',
			title: '一拍即响。',
			text: `给音效垫放一个文件，裁掉多余的部分，选好颜色，再决定按下去会发生什么。格式不用操心：${NAME} 会转换成调音台能用的格式。`
		},
		record: {
			above: '录音',
			title: '录下来，才算数。',
			text: '在调音台上或者在电脑上都能开始、暂停录音，录好之后再传到电脑里。存储卡不用拔。'
		},
		app: {
			above: '应用',
			title: '大处着眼。',
			text: '每个通道一整页，增益放在正中间。第一天用起来很简单，需要均衡器和其他功能时，打开一个开关就行。'
		},
		setup: {
			above: 'Show',
			title: '一切照旧。',
			text: '整台调音台的设置存成一个文件，叫 Show。放心试，随便改，然后原样恢复。密码默认不会存进去，除非你要求。'
		},
		apps: {
			above: '电脑的声音',
			title: '调低游戏，别调低朋友。',
			text: `在 Linux 上，${NAME} 能把每个应用分到你选的推子上：音乐一个，游戏一个，聊天再一个。`
		},
		download: { above: '', title: '该你开麦了。', text: '' }
	},
	channels: ['人声', '嘉宾', '网络', '聊天', '游戏', '音乐']
};

export const DOWNLOAD: DownloadCopy = {
	button: { plain: '下载', soon: '即将推出', file: '下载 {name} 版' },
	title: '一个文件，就是你的了。',
	text: '不用账号，不用注册。一切都留在你的电脑里。',
	soonText: `第一批安装包正在准备中。在那之前，可以从源代码编译 ${NAME}。`,
	soonPrivate: '第一批安装包正在准备中。源代码将随第一个版本一起发布。',
	unknownText: '生成这个页面时 GitHub 没有响应，所以这里列不出文件。',
	beta: '这是测试版：只有很少的功能在真实的调音台上得到确认。请不要第一次就在直播中使用，并先备份你的设置。',
	betaShort: '测试版',
	system: '系统',
	family: '发行版',
	bsd: '哪个 BSD',
	processor: '处理器',
	systems: { linux: 'Linux', windows: 'Windows', macos: 'macOS', bsd: 'BSD' },
	families: { debian: 'Debian、Ubuntu', fedora: 'Fedora', rhel: 'RHEL、AlmaLinux、Rocky', suse: 'openSUSE', arch: 'Arch', alpine: 'Alpine、postmarketOS', void: 'Void', slackware: 'Slackware', nix: 'NixOS、Nix', other: '其他发行版' },
	bsds: { freebsd14: 'FreeBSD 14', freebsd15: 'FreeBSD 15', openbsd: 'OpenBSD', netbsd: 'NetBSD', dragonfly: 'DragonFly BSD' },
	distribution: '你的发行版',
	distributionHint: '输入名称，例如 Ubuntu 或 Bazzite',
	needsFrom: '需要基于 {base} {from} 或更新版本的系统。',
	install: { title: '安装这个文件', text: '在保存文件的文件夹中运行下面的命令。它会安装该文件及其所需的组件，不会自动更新。' },
	nix: { title: '使用 Nix', text: '没有可下载的文件：Nix 会用项目的源代码构建程序。指南中的 NixOS 模块还会安装访问规则和防冻结保护。' },
	more: '适用于这台电脑的其他文件：',
	processors: { 'x86-64': 'Intel 或 AMD，64 位', arm64: 'ARM，64 位', armv7: 'ARM，32 位', riscv64: 'RISC-V', x86: 'Intel 或 AMD，32 位' },
	preparing: '{name} 的文件正在准备中。',
	repository: { title: '使用软件包管理器', text: `推荐方式。这些命令会添加 ${NAME} 的签名软件源，并安装已经编译好的版本。之后的新版本会随系统更新一起到来。` },
	setup: '一个文件，适用于所有处理器',
	portable: { exe: '便携版程序', exeText: '一个文件，适合放在 U 盘里，或用在不能安装软件的电脑上。它把设置保存在自己旁边。', zip: '压缩包', zipText: '同样无需安装，并且还包含命令行程序（bin\\openstentor.exe）。' },
	store: '从 Microsoft Store 获取',
	mac: '一个应用，同时支持 Apple 芯片和 Intel。',
	bsdNote: '在虚拟机里试过，没有连接调音台。只有 FreeBSD 能通过 hidraw 连接调音台；其他系统只能用模拟调音台打开界面。',
	arch: '在 Arch 上，请用仓库里的 PKGBUILD 自己构建软件包。',
	source: '从源代码编译',
	sourceText: '需要 Rust 1.92 或更高版本。加上 --demo，没有调音台也能试用。',
	checksum: '校验值',
	copy: '复制',
	copied: '已复制',
	next: '接下来两件事',
	steps: [
		{ title: '保护调音台', text: 'rpm、deb 和 Arch 的安装包会装上一个小小的守护程序，防止程序停止读取调音台的数据时调音台卡死：不需要任何设置。AppImage 做不到这一点，请阅读安装指南。' },
		{ title: '接上电脑', text: `把调音台的 USB 1 接口连到电脑上，再打开 ${NAME}。它会自己找到调音台。` }
	],
	guide: '安装指南',
	every: '全部文件',
	needsScript: '所有文件都在下载页面。',
	compatible: {
		title: '适用范围',
		rows: [
			['调音台', `${COMPATIBLE}，在固件 1.7.7 上研究过。Duo 还没有试过。`],
			['Linux', 'Intel 和 AMD，64 位，已用调音台试过。ARM、32 位和 RISC-V：从未试过。'],
			['Windows 和 macOS', '在测试机器上打开过，从未连接调音台。'],
			['BSD', '在虚拟机里试过，没有连接调音台。'],
			['把应用分到推子上', '需要 Linux 和 PipeWire。'],
			['固件更新', '仍然在调音台上完成，或者用官方应用。']
		],
		state: `${NAME} 刚起步不久，有些设置只在模拟调音台上试过。究竟是哪些，功能列表里逐项写明。`,
		features: '功能列表',
		tests: '测试结果'
	}
};
