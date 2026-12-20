import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DownloadCopy, HomeCopy } from '../types.ts';


export const COPY: HomeCopy = {
	title: `${NAME}：${COMPATIBLE} 开源控制软件`,
	description: `免费开源的应用，在 Linux 上控制 ${COMPATIBLE}：麦克风、推子、混音、音效垫、录音。Windows 和 macOS 版本仍在测试。`,
	note: '独立项目，与 RØDE 没有关联。',
	pictured: `RØDE 的 ${COMPATIBLE}`,
	plain: `${NAME} 是一款免费开源的应用，用来控制你的 ${COMPATIBLE}。`,
	console: '模拟调音台',
	screen: `${NAME} 里一个通道的页面：中间是调到 39 dB 的大号增益旋钮，外圈显示人声的电平，下面是输入源、麦克风和人声预设。`,
	film: { skip: '跳过动画', again: '再看一遍' },
	controls: { record: '录音', fader: '推子 {number}', pad: '音效垫 {number}，{name}' },
	scenes: {
		opening: { title: '有声，\n有色。', text: `免费开源的 ${COMPATIBLE} 控制软件` },
		voice: {
			title: '设置麦克风',
			text: `选好麦克风型号，开口说话，${NAME} 会建议一个增益值。48 V 开关、滤波器和压缩器在同一页，名称和调音台上的一样。`
		},
		faders: {
			title: '推子，在哪边推都行',
			text: '在调音台上推动推子，屏幕上的推子会跟着动；在屏幕上推，声音也会跟着变。三个虚拟推子和六个实体推子画在一起。'
		},
		mixes: {
			title: '每个人听到什么，由你决定',
			text: '耳机、音箱、直播、通话：每个输出都有自己的混音。如果嘉宾听到了自己声音的回声，就把他的声音从返送给他的混音里去掉。'
		},
		pads: {
			title: '64 个音效垫等你来填',
			text: `在电脑上选一个文件，裁剪好，再给音效垫选个颜色。不管是 MP3、FLAC 还是别的格式，${NAME} 都会转换成调音台能用的格式。`
		},
		obs: {
			title: '用调音台控制 OBS',
			text: '按一个音效垫，场景就切到直播画面，画面还在时它一直亮着。另一个音效垫开始推流或录制，推子则调节 OBS 里某个来源的音量。'
		},
		everywhere: {
			title: '把调音台的声音送到任何地方',
			text: '送到网络电台或家里的任何设备，用调音台的混音或你自己的混音。'
		},
		guests: {
			title: '用一个链接请嘉宾进来',
			text: '嘉宾在浏览器里打开链接，不用账号，也不用安装，声音就到了一个推子上。导播间通过对讲回话。'
		},
		record: {
			title: '不用拔卡，直接复制录音',
			text: '在电脑上或调音台上开始录音，然后通过 USB 线把文件复制过来。'
		},
		app: {
			title: '每个通道一页',
			text: '“简单”模式显示增益、麦克风和预设。“高级”模式再加上均衡器、压缩器和其他所有功能。'
		},
		setup: {
			title: '把整台调音台存进一个文件',
			text: '通道、混音和音效垫调成满意的样子后，把它们全部保存下来。以后可以对比，也可以恢复。密码默认不会存进去，除非你要求。'
		},
		apps: {
			title: '调低游戏，别调低朋友。',
			text: `在 Linux 上，每个应用都可以有自己的推子，比如音乐一个，Discord 一个。`
		},
		download: { title: `下载 ${NAME}`, text: '' }
	},
	obs: { scenes: ['摄像头', '游戏', '屏幕', '休息'], live: '直播中' },
	everywhere: {
		places: [
			['网络电台', 'Icecast、SHOUTcast、AzuraCast'],
			['局域网', 'VLC、VBAN、RTSP、NDI®'],
			['手机', '在浏览器里打开一个链接'],
			['OBS', '每个通道各占一轨，带着自己的名字']
		],
		notice: 'NDI® 是 Vizrt NDI AB 的注册商标。',
		guides: '分步指南'
	},
	channels: ['人声', '嘉宾', '网络', '聊天', '游戏', '音乐']
};

export const DOWNLOAD: DownloadCopy = {
	button: { plain: '下载', soon: '即将推出', file: '下载 {name} 版' },
	title: '适合你系统的文件',
	text: '不需要创建账号，你的设置都留在你的电脑里。',
	soonText: `第一批安装包正在准备中。在那之前，你可以用源代码自己编译 ${NAME}。`,
	soonPrivate: '第一批安装包正在准备中。源代码将随第一个版本一起发布。',
	unknownText: '生成这个页面时 GitHub 没有响应，所以文件列表缺失。',
	beta: '这是测试版，目前在真实调音台上试过的功能还很少。请不要第一次运行就用在直播里，并先备份你的设置。',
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
	needsFrom: '最低版本：{base} {from}。',
	install: { title: '安装这个文件', text: '在保存文件的文件夹中运行下面的命令。它会安装该文件及其所需的组件，不会自动更新。' },
	nix: { title: '使用 Nix', text: '没有可下载的文件：Nix 会用项目的源代码构建程序。指南中的 NixOS 模块还会安装访问规则和防冻结保护。' },
	more: '适用于这台电脑的其他文件：',
	processors: { 'x86-64': 'Intel 或 AMD，64 位', arm64: 'ARM，64 位', armv7: 'ARM，32 位', riscv64: 'RISC-V', x86: 'Intel 或 AMD，32 位' },
	preparing: '{name} 的文件正在准备中。',
	repository: { title: '使用软件包管理器', text: `这是推荐的方式。这些命令会添加 packages.baptgosse.eu 上的签名软件源（里面也有其他程序），并安装编译好的版本。之后的更新会随系统更新一起到来。` },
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
	next: '安装好之后',
	steps: [
		{ title: '保护调音台', text: '程序停止读取调音台数据时，调音台可能会卡死。rpm、deb 和 Arch 的安装包会装上一个小小的守护程序来避免这种情况，不需要任何设置。AppImage 装不了它，这种情况请阅读安装指南。' },
		{ title: '接上调音台', text: `把调音台的 USB 1 接口连到电脑上，再打开 ${NAME}，它会自己找到调音台。` }
	],
	guide: '安装指南',
	every: '全部文件',
	needsScript: '所有文件都在下载页面。',
	compatible: {
		title: '兼容性',
		rows: [
			['调音台', `${COMPATIBLE}，在固件 1.7.7 上研究过。Duo 还没有试过。`],
			['Linux', 'Intel 和 AMD，64 位，已用调音台试过。ARM、32 位和 RISC-V：从未试过。'],
			['Windows 和 macOS', '在测试机器上打开过，从未连接调音台。'],
			['BSD', '在虚拟机里试过，没有连接调音台。'],
			['把应用分到推子上', '需要 Linux 和 PipeWire。'],
			['固件更新', '仍然在调音台上完成，或者用官方应用。']
		],
		state: `${NAME} 还很年轻，有些设置只在模拟调音台上试过。具体是哪些，功能列表里有说明。`,
		features: '功能列表',
		tests: '测试结果'
	}
};
