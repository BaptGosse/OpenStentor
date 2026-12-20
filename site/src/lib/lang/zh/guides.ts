import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { GuidesBundle, Library, Words } from '../types.ts';

const PARAMETER = 'usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400';

export const WORDS: Words = {
	guides: '指南',
	guidesIntro: `这里是对用户常问问题的简短解答：把 ${COMPATIBLE} 连到电脑上，主要是在 Linux 上。不用 ${NAME} 也一样有帮助。`,
	home: '首页',
	onThisPage: '本页内容',
	questions: '常见问题',
	related: '其他指南',
	checkedOn: '最后核对：{date}。',
	independence: `${NAME} 是独立项目，与 RØDE Microphones 没有任何关联或隶属关系，未获得其认可，也不由其提供支持。RØDE 和 RØDECaster 是其所有者的商标，在此仅用于说明本软件适用于哪款设备。`,
	more: '其他内容',
	moreText: '想安装 OpenStentor、让它自动化运行，或者看看现在哪些功能已经能用：',
	status: `${NAME} 仍在开发中，各项功能正在真实的 ${COMPATIBLE} 上逐一检验，每个页面都会说明还有什么没有试过。`,
	back: '全部指南'
};

export const LIBRARY: Library = {
	linux: {
		slug: 'rodecaster-linux-shiyong',
		title: `在 Linux 上使用 ${COMPATIBLE}`,
		seoTitle: '在 Linux 上使用 RØDECaster',
		description: 'RODECaster Pro 2 在 Linux 上可以当 USB 声卡使用，不需要驱动。USB 模式、PipeWire 里的多轨，以及防止卡死的设置。',
		summary: '不用安装任何东西就能用的功能、USB 模式、PipeWire 里的多轨，以及如何避免调音台卡死。',
		lead: `声音和 microSD 卡不用安装任何东西就能用：电脑会识别出一块普通的 USB 声卡和一个普通的 exFAT 磁盘。不过 RØDECaster App 只有 Windows 和 macOS 版，RØDE 也表示官方不支持 Linux。下面的内容是在固件 1.7.7 的调音台上、使用 PipeWire 采集的。`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'at-a-glance',
				title: '一览',
				blocks: [
					{
						table: {
							head: ['你想做的事', '在 Linux 上'],
							rows: [
								['通过 USB 向调音台播放声音，并从它录音', '免驱动，直接能用'],
								['每个推子单独录一条音轨（多轨录音）', '能用：先[看通道](#multitrack)，再[用 OBS 录](guide:obs)'],
								['推子、混音、效果、音效垫和录到存储卡', '在调音台上完成，有没有电脑都行'],
								['把录音拷到电脑', '能用：[三种方法](guide:recordings)'],
								['把声音放到音效垫上', 'Windows 和 macOS 上用 RØDE 的应用。Linux 上见：[做法](guide:pads)'],
								['让每个应用走各自的推子', '通过 PipeWire 实现：[做法](guide:faders)'],
								['在电脑上改设置', `RØDE 没有 Linux 版应用。${NAME} 覆盖其中一部分：[功能列表](features)`],
								['避免调音台卡死', '用 OpenStentor 安装包里的守护程序，或者改内核参数：[见下文](#freeze)']
							]
						}
					}
				]
			},
			{
				id: 'works',
				title: '不装任何软件就能用的功能',
				blocks: [
					{
						ul: [
							'**USB 声音。** 和任何 USB 声卡一样，可以通过 PipeWire、PulseAudio 或 ALSA 播放和录音。RØDE 帮助中心说，它的 USB 产品在 Linux 上很可能会被识别为通用 USB 音频设备，不需要 RØDE 自己的软件（[RØDE：Linux 支持](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers)）。',
							'**在调音台上做的一切。** 推子、静音、混音、效果、SMART 音效垫和录到存储卡，都不需要电脑。',
							'**存储卡。** 把 microSD 卡取出来，插进读卡器读取，或者让调音台通过 USB 把卡开放给电脑：见[拷贝录音](guide:recordings)。'
						]
					}
				]
			},
			{
				id: 'missing',
				title: '缺少什么',
				blocks: [
					{
						ul: [
							'**RØDECaster App。** 它用来在电脑上设置调音台（设置、音效垫、Show、固件），只有 Windows 和 macOS 版。它的前身 RØDE Central 也只有 Windows 和 macOS 版。',
							'**虚拟设备。** 在 Windows 和 macOS 上，RØDE 的驱动会把 Game、Music、A 和 B 添加为单独的输出。在 Linux 上不需要驱动，因为这些输出就是普通的 USB 通道：[怎么用](guide:faders)。',
							`**固件更新。** 通过 RØDE 的应用进行。${NAME} 不更新固件。`
						]
					},
					{ p: `${NAME} 是一款免费开源的应用，可以让你在 Linux 上完成其中一部分。[功能列表](features)说明了哪些已经能用，哪些只在模拟调音台上试过，哪些仍要在调音台上完成。` }
				]
			},
			{
				id: 'usb-modes',
				title: 'USB 模式',
				blocks: [
					{ p: '改动调音台的 USB 设置，它的 USB 标识也会跟着变。厂商 ID 始终是 `19f7`。用调音台的 USB 1 接口连接电脑，然后查看 ID：' },
					{ code: 'lsusb -d 19f7:' },
					{
						table: {
							head: ['调音台设置', 'USB 标识', '在 Linux 上'],
							rows: [
								['多轨关闭，标准 USB 1 输入', '`19f7:0037`', '立体声混音。尚未采集。'],
								['多轨开启（推子前或推子后），标准 USB 1 输入', '`19f7:0092`', '多轨采集。尚未采集。'],
								['多轨关闭，扩展 USB 1 输入', '`19f7:0078`', '尚未采集。'],
								['多轨开启，扩展 USB 1 输入', '`19f7:0094`', '数据采集自真实的调音台：[各个通道](#multitrack)。'],
								['USB 2 接口', '`19f7:0026`', '第二块声卡。它不接受命令。'],
								['固件更新', '`19f7:0030`', '调音台正在更新：别动它。']
							]
						}
					},
					{ p: '按 RØDE 的指南，多轨在调音台的设置里开启，依次进入 Outputs、Multitrack、USB（中文界面为“输出”“多轨”“USB”）。切换模式时，调音台会从 USB 总线上消失几秒，再以另一个标识回来。' }
				]
			},
			{
				id: 'multitrack',
				title: 'PipeWire 里的多轨',
				blocks: [
					{ p: '多轨开启并选择扩展 USB 1 输入（`19f7:0094`）时，PipeWire 会为调音台列出下面这些设备，数据采集自一台固件为 1.7.7 的 Pro II：' },
					{
						table: {
							head: ['方向', '名称', '数量'],
							rows: [
								['播放（送往调音台）', 'System、Chat、Game、Music、Virtual A、Virtual B', '6 个立体声输出'],
								['采集（来自调音台）', 'Main、Fader 1 到 6、Virtual Fader 1 到 3', '10 个立体声输入'],
								['通话', '“Chat”用来播放，“Microphone”用来收听', '单独的一对立体声']
							]
						}
					},
					{ p: '从固件 1.7.3 起，编号的音轨跟随调音台上推子的顺序，总混音仍在第一对。打开 `wpctl status`、`pavucontrol` 或 `qpwgraph` 就能看到它们，然后在 OBS、Ardour、Reaper 或 Audacity 里把每一个选作输入。' },
					{ p: '如果你只看到一个立体声的“Analog”或“Digital”设备，可能是你的系统还不认识这台调音台：先更新系统。然后打开声卡的配置（profile）列表，它在 `pavucontrol` 的“Configuration”（配置）标签页里，试试 Pro Audio 配置，它会把每个通道显示成单独的端口。有一位用户反馈，它在这款调音台上可用。' }
				]
			},
			{
				id: 'freeze',
				title: '避免调音台卡死',
				blocks: [
					{ p: `测试中，播放声音和读取存储卡从来没有让调音台卡死过。问题出在从电脑上控制它的程序上，${NAME} 也包括在内。这类程序打开会话之后，调音台会把每一次变化都报告给它，比如推子动了一下，然后等电脑把数据读走。如果程序关闭或崩溃，就没有人再读了，调音台会一直等下去。推子和按键不再响应，只能重启调音台。` },
					{ p: '要避免这种情况，需要有东西一直在读取。Linux 内核可以用一个参数做到，`HID_QUIRK_ALWAYS_POLL`。下面是适用于 Pro II 的一行，涵盖上表中的四种 USB 模式：' },
					{ code: PARAMETER },
					{
						ul: [
							'Fedora 以及其他带 grubby 的系统：`sudo grubby --update-kernel=ALL --args="…"`，参数用上面那一行。',
							'其他使用 GRUB 的系统：把它加到 `GRUB_CMDLINE_LINUX` 里（在 `/etc/default/grub` 中），然后运行 `update-grub` 或 `grub2-mkconfig`。',
							'systemd-boot：加到 `/etc/kernel/cmdline`，然后重新安装内核条目。'
						]
					},
					{ p: '然后重启电脑，因为内核只在启动时读取这个参数。内核一共只接受四条这样的设置，所有设备合计，所以不要抄更长的列表。如果你已经有一个 `usbhid.quirks`，请把两者合并，否则第二个会覆盖第一个。' },
					{ note: `${NAME} 的 rpm、deb 和 Arch 安装包会装上一个小服务，也就是守护程序，它不需要内核参数，也不需要重启。接上调音台时它就会启动，读取调音台发来的数据并丢弃。它仍在测试中。如果守护程序和内核参数都没有启用，${NAME} 会拒绝打开调音台，它的辅助工具 \`openstentor-protect\` 会先告诉你要改什么，再帮你设置参数。` },
					{ p: '如果调音台已经卡死，重启它即可。更多细节见[关于卡死保护的帮助页面](docs:install#freeze-protection)。' }
				]
			},
			{
				id: 'where',
				title: `${NAME} 能做什么`,
				blocks: [
					{ p: `${NAME} 能实时显示调音台的状态，并让你在电脑上控制它：人声处理、推子、混音、音效垫、录音和 Show。它免费，采用 MPL 2.0 许可证，优先为 Linux 开发。Windows 和 macOS 版本还没有连接调音台试用过。你可以[下载它](downloads)，也可以看看[它的功能列表](features)。` }
				]
			}
		],
		questions: [
			[`${COMPATIBLE} 在 Linux 上有 RØDE 官方应用吗？`, '没有。RØDECaster App 只有 Windows 和 macOS 版，RØDE 也说它的软件官方不支持 Linux。调音台本身会被识别为 USB 音频设备。'],
			['RODECaster Pro 2 能配合 PipeWire 使用吗？', '可以，声音没问题。在固件 1.7.7、多轨加扩展输入的模式下，PipeWire 会列出六个立体声输出和十个立体声输入。其他模式尚未采集。'],
			['我的 RODECaster Pro 2 在 Linux 上识别不到，该查什么？', '用能传数据的线接到 USB 1 接口，然后运行 `lsusb -d 19f7:`，看系统能不能识别它。接着看 `wpctl status`，更新 PipeWire 和音频配置，再试试声卡的 Pro Audio 配置。USB 2 接口是另一块独立的声卡。[识别不到或没有声音](guide:detect)这篇指南会逐步带你检查。'],
			['为什么我调音台的推子卡死了？', '有程序在控制调音台，后来不再读取它发来的数据，调音台还在等着被读取。重启调音台就能恢复。OpenStentor 安装包里的守护程序，或本页的内核参数，可以避免它再次发生。'],
			['在 Linux 上能让每个推子单独录一条音轨吗？', '可以。多轨开启后，每个推子在 PipeWire 里都是一个单独的输入，OBS、Ardour、Reaper 或 Audacity 应该可以分别录制。[OBS 指南](guide:obs)列出了这些输入，也说明了哪些还没有试过。'],
			['我刚接上调音台，从哪里开始？', '把它接到 USB 1 接口，打开 OpenStentor。第一次启动时，一旦有调音台应答，设置向导会自己打开。向导共六步，每一步都可以跳过：语言和主题、调音台及其固件、麦克风、耳机、推子的安排，以及已设置的内容。之后可以从“设置”和“关于”再次打开。不会在调音台上新建、清除或重置任何内容。这一点还没有在真实调音台上试过。']
		]
	},

	pads: {
		slug: 'rodecaster-yinxiaodian-daoru',
		title: `给 ${COMPATIBLE} 的音效垫导入音效`,
		seoTitle: '给 RØDECaster 音效垫导入音效',
		description: '在电脑上把 WAV 或 MP3 文件加载到 RODECaster Pro 2 的音效垫：调音台接受什么，以及在 Linux 上不用 RØDE 的应用怎么做。',
		summary: '音效垫接受的文件，以及加载它们的方式，包括在 Linux 上。',
		lead: `${COMPATIBLE} 的音效垫可以播放 WAV 或 MP3 文件。在 Windows 和 macOS 上，把文件拖进 RØDE 的应用就能加载。在 Linux 上，${NAME} 可以做到。你也可以直接在调音台上把声音录进音效垫，不需要电脑。`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'accepts',
				title: '调音台接受什么',
				blocks: [
					{
						ul: [
							'WAV 或 MP3 文件，这是 RØDE 指南里写的。调音台会删除它读不了的文件。',
							'每组八个音效垫，共八组：64 个声音，存放在 4 GB 的内部存储里。',
							'把声音放到一个音效垫上，会替换原来在那里的声音。'
						]
					},
					{ p: `调音台播放的是 48 kHz、24 位的立体声 WAV。其他文件 ${NAME} 会自动转换。想自己用 ffmpeg 转换：` },
					{ code: 'ffmpeg -i my-sound.ogg -ar 48000 -ac 2 -c:a pcm_s24le my-sound.wav' }
				]
			},
			{
				id: 'ways',
				title: '导入音效垫的几种方式',
				blocks: [
					{
						ul: [
							'**在调音台上。** 把调音台上的某个信号源录进音效垫，不需要电脑。见 RØDE 的 [SMART 音效垫指南](https://rode.com/en/user-guides/rodecaster-pro-ii/using-the-smart-pads)。',
							'**用 RØDE 的应用，** 在 Windows 或 macOS 上：把调音台接到 USB 1，再把文件拖到音效垫上。',
							`**用 ${NAME}**，在 Linux 上：在“音效垫”页面选择文件。`
						]
					},
					{ p: '在传输模式下，调音台会把存放音效垫的存储空间当作 USB 磁盘借出，所以文件管理器可以往里复制声音。不过最好别这样做，因为 RØDE 没有公开这块存储空间的组织方式。' }
				]
			},
			{
				id: 'linux',
				title: `在 Linux 上用 ${NAME}`,
				blocks: [
					{
						ol: [
							'把调音台接到 USB 1 接口，打开应用。',
							'打开“音效垫”页面，选一个音效垫，或者一个空位。',
							'点“添加声音”，选择你的文件。'
						]
					},
					{ p: '接下来应用会自己完成这些步骤：让调音台进入传输模式，等它的存储作为 USB 磁盘出现（如果你的桌面没有自动挂载，就用 `udisksctl` 挂载），把文件拷进音效垫的文件夹，卸载磁盘，再让调音台退出传输模式。' },
					{ p: '转换需要 `ffmpeg`，挂载需要 `udisks2`，文件对话框需要 `zenity` 或 `kdialog`。RPM 和 deb 软件包会装上它们。没有对话框工具时，页面会显示一个输入框，让你填写文件路径。' },
					{ note: '传输期间，调音台没有声音，它的控件也不响应，所以不要在直播时做这件事。结束时调音台总会退出传输模式，即使出错、你取消，或者关闭了应用，也是如此。如果它偶尔还停留在传输模式，拔掉 USB 线再接上。' },
					{ p: `把声音发送到音效垫这一步，已经在真实的 ${COMPATIBLE} 上试过，可以正常工作。音效垫的其他设置到目前为止只在模拟调音台上试过：见[功能列表](features)和[测试结果](tests)。` }
				]
			}
		],
		questions: [
			['音效垫上能放哪些文件？', 'WAV 和 MP3。其他格式要先转换，应用会用 ffmpeg 来完成。'],
			['RODECaster Pro 2 能存多少个声音？', '六十四个，每个音效垫一个：八组，每组八个音效垫。内部存储是 4 GB。'],
			['不用 RØDE 的应用也能导入音效垫吗？', '可以。你可以在调音台上直接录进音效垫，也可以用能处理传输模式的应用，比如 Linux 上的 OpenStentor。'],
			['为什么导入音效垫时声音停了？', '为了把存储空间借给电脑，调音台会进入传输模式，同时切断它的声音和控件。传输结束后一切恢复。'],
			['音效垫能播放电脑里的声音吗？', '可以，用 OpenStentor。在触发型音效垫的编辑器里，“在这台电脑上”可以播放声音、发送键盘快捷键或运行命令。OpenStentor 必须保持打开。这一点还没有在真实调音台上试过。'],
			['怎么播放不在调音台上的声音？', '在 OpenStentor 的“音效垫”页面上有第二面，叫“在这台电脑上”。上面是一块块音效键，每一块播放声音库里的一个声音，想要多少都可以。音效键可以通过点击、调音台的 MIDI 触发音效垫、键盘快捷键或命令行来播放。声音走常用输出，或走调音台的一个通道，这样就能进入直播流。不会向调音台写入任何内容。这一点还没有在真实调音台上试过。']
		]
	},

	recordings: {
		slug: 'rodecaster-luyin-daochu',
		title: `把 ${COMPATIBLE} 的录音拷到电脑`,
		seoTitle: '把 RØDECaster 的录音导到电脑',
		description: '把 RODECaster Pro 2 的录音复制到 Linux 电脑的三种方式：用读卡器、通过 USB 线，或者用 OpenStentor。',
		summary: '用读卡器、通过 USB 线，或者用会检查每个文件的 OpenStentor。',
		lead: `${COMPATIBLE} 的录音存放在它的 microSD 卡（或 USB 驱动器）上，是 24 位、48 kHz 的 WAV 文件。复制时，你可以把卡插进读卡器，也可以让调音台通过 USB 借出存储卡，或者用 ${NAME}，它还会检查复制出来的文件是否完整。`,
		published: '2026-12-16',
		modified: '2026-12-19',
		sections: [
			{
				id: 'reader',
				title: '用读卡器读卡',
				blocks: [
					{
						ol: [
							'先停止录音并关掉调音台，或者在调音台的菜单里弹出存储卡。',
							'取出 microSD 卡，插进读卡器。',
							'在文件管理器里打开它，复制文件。这张卡是 exFAT 格式，Linux 从内核 5.7 起不用额外安装就能读取。内核更旧的话，请安装 `exfatprogs` 或 `exfat-fuse`。',
							'拔出之前，先在文件管理器里弹出这张卡。'
						]
					},
					{ p: '文件在名为 `RODECaster` 的文件夹里，每次录音一个子文件夹，用编号和日期命名。这是 RØDE 在帮助中心里的说明（[把播客传到电脑](https://help.rode.com/hc/en-us/articles/10983661939471)）。开启多轨录音时，每次录音里还有各个通道的音轨。' }
				]
			},
			{
				id: 'transfer',
				title: '通过 USB 的传输模式',
				blocks: [
					{ p: '把调音台的 USB 1 接口连到电脑上。只有应用提出要求时，调音台才会借出它的存储卡，这就是“传输模式”，RØDE 的应用在 Windows 和 macOS 上会启动它。之后存储卡会作为一个单独的 USB 磁盘出现在电脑上，标签是 `RodeCaster`，格式同样是 exFAT，文件夹也和上面所说的一样。' },
					{ p: '在此期间，调音台会表现得好像卡被拔掉了，并切断音频，所以不要在直播时这样做。如果线拔到一半，重新插上，再从头开始。' }
				]
			},
			{
				id: 'app',
				title: `用 ${NAME}`,
				blocks: [
					{
						ol: [
							'打开“录音”页面。',
							'勾选你想要的录音。',
							'点“复制到这台电脑”，选择文件夹。'
						]
					},
					{
						ul: [
							'应用向调音台请求传输模式，只打开它的存储卡，结束时再还给它。',
							'它不会往存储卡里写入任何东西，也不会删除任何东西。',
							'复制完成后，它会比较每个文件的大小和 SHA-256。',
							'复制中断后，它会从中断的地方继续。已经复制过的录音会在列表里标出来。',
							'“在这台电脑上收听”会播放这台电脑上已有的录音副本。没有副本时，“复制并在此收听”会先复制，复制结束后再播放。 它还可以用 ffmpeg 把音轨导出为 FLAC 或 MP3。',
							'当调音台自己播放存储卡上的录音时，声音会从调音台自己的输出出去，不会到这台电脑，页面会这样说明：电脑没有声音并不是故障。'
						]
					},
					{ note: `用 ${NAME} 复制，目前只在模拟调音台上试过，还要在真实的 ${COMPATIBLE} 上确认。如果调音台一直停在传输模式，拔掉 USB 线再接上。` }
				]
			}
		],
		questions: [
			['RODECaster Pro 2 的录音存在哪里？', '存在 microSD 卡上，或者 USB-C 存储设备上，是 24 位、48 kHz 的 WAV 文件。调音台可以同时录到两处。'],
			['拷贝录音需要 RØDE 的应用吗？', '不需要，你可以直接取出存储卡，放进读卡器。不过通过 USB 线复制时，需要一个能向调音台请求传输模式的应用。'],
			['Linux 能读调音台的存储卡吗？', '能。这张卡是 exFAT 格式，Linux 内核 5.7 及以上不需要额外的软件包就能读。'],
			['调音台开着的时候取卡安全吗？', '照 RØDE 的建议，先在调音台的菜单里弹出，或者先关机，绝不要在录音期间取卡。']
		]
	},

	faders: {
		slug: 'rodecaster-yingyong-fenpei-tuizi',
		title: '让每个应用走各自的 RØDECaster 推子',
		seoTitle: '每个应用一个 RØDECaster 推子',
		description: '在装有 PipeWire 的 Linux 上，把游戏、音乐和聊天分别送到 RODECaster Pro 2 的不同推子上，并分别调节音量。',
		summary: '让游戏、音乐和聊天各用一个推子，用 PipeWire，不需要驱动。',
		lead: `想把游戏声音调小，又不想让朋友的声音变小，每个应用就得走各自的通道。在 Windows 和 macOS 上，这由 RØDE 的驱动负责。在 Linux 上不需要驱动：${COMPATIBLE} 的通道本来就是 USB 输出，PipeWire 可以把应用送到你想要的那一个。`,
		published: '2026-12-16',
		modified: '2026-12-19',
		sections: [
			{
				id: 'setup',
				title: '设置调音台',
				blocks: [
					{ p: '打开多轨，并在调音台的 USB 设置里选择扩展 USB 1 输入。调音台随后会以 `19f7:0094` 的身份回到 USB 总线上。这是目前唯一采集过的模式，其他模式[列在这里](guide:linux#usb-modes)。检查方法：' },
					{ code: 'lsusb -d 19f7:\nwpctl status' },
					{ p: '播放一侧应该列出六个输出：RODECaster Pro II System、Chat、Game、Music、Virtual A 和 Virtual B。在调音台上，每一个都是混音器里的一个通道，你需要给它分配一个推子。' }
				]
			},
			{
				id: 'by-hand',
				title: '手动把应用移到另一个推子',
				blocks: [
					{ p: '启动应用并播放点什么。然后任选一种：' },
					{
						ul: [
							'打开 `pavucontrol`，进入“回放”（Playback）标签页，在每个应用的下拉列表里选择它的输出，或者',
							'在终端里找到音频流和输出，再把前者移到后者：'
						]
					},
					{ code: 'pactl list short sink-inputs\npactl list short sinks\npactl move-sink-input STREAM OUTPUT' },
					{ p: '两种方式都经过 PipeWire 的 PulseAudio 层。这个改动在你关闭应用之前一直有效。' },
					{
						ul: [
							'**通话。** 双向都用 Chat 这一对：RODECaster Pro II Chat 作为输出，RODECaster Pro II Microphone 作为通话应用的输入。调音台会把通话对象从他听到的声音里去掉。在 Linux 上还没有试过真实的通话。',
							'**自己选定了设备的应用**（有些通话应用和游戏会这样）不能从外部移动。你需要在它的设置里更换设备。',
							'**回路。** 不要把调音台录下的内容再送回它自己的输出，否则你会听到自己的声音。'
						]
					}
				]
			},
			{
				id: 'app',
				title: `用 ${NAME}`,
				blocks: [
					{ p: '“电脑”页的“播放”标签页为调音台的每个通道设一个条带，一个接一个，颜色和它的推子一致。每个应用是它所播放的条带里的一行，带有名称、声音出来时的“播放中”和一盏灯、音量和静音按键。正在播放的应用排在前面。把一行拖到另一个条带（空条带写着“把应用拖到这里”），或者使用它的菜单。选择“总是在这里”后，应用下次会回到同一个推子，它的行上写着“在 … 上播放”。如果某个应用坚持使用自己的设备，它的行会说明，并告诉你该改哪个设置。' },
					{ p: '如果应用把正在播放的内容告诉系统，它那一行就会显示歌曲或视频，而不是“播放中”。这样你就能认出网页应用，因为它显示的是浏览器的名称。如果一个应用有多个声音，比如浏览器的两个标签页，就在它的菜单里选择“每个声音一行”：每个声音就有了自己的通道、音量和静音键。' },
					{ note: 'OpenStentor 在你要求之前不会移动任何东西。' }
				]
			}
		],
		questions: [
			['在 Linux 上能把 Discord、游戏和 Spotify 放到不同的推子上吗？', '可以，调音台要处于多轨扩展模式。这时 Chat、Game 和 Music 就和其他输出一样是 PipeWire 的输出，你把每个应用送到想要的那一个。'],
			['在 Linux 上需要 RØDE 的虚拟设备驱动吗？', '不需要。那个驱动是给 Windows 和 macOS 的。在 Linux 上，只要调音台以正确的模式连接，通道就会出现。'],
			['为什么应用重启后又回到了主输出？', '因为用 pavucontrol 或 pactl 做的移动不会被保存。在 OpenStentor 里，“总是在这里”会记住它。'],
			['通话该用哪个输出？', '用 Chat 这一对，既作输出，也作通话应用的输入。调音台会把通话对象从他听到的声音里去掉。'],
			['可以给通道起自己的名字吗？', '在调音台上，通道用信号源的名字。在 OpenStentor 里，你可以在“通道”页面输入另一个名字。它会显示在应用的各个地方，但只保存在电脑上，调音台并不知道。'],
			['怎么把麦克风放到另一个推子上？', '在 OpenStentor 里，按“通道”页面顶部的“整理通道”，然后把音源拖到你想要的推子上。也可以先按一个音源，再按它要去的位置。整理时不会写入任何内容。应用任何改动之前，如果有音源一到就会被听到，页面会先询问；如果是可能引起啸叫的麦克风，也会特别说明。这一点还没有在真实调音台上试过。']
		]
	},

	virtual: {
		slug: 'jinghua-maikefeng-yong-yu-discord-huo-obs',
		title: '为 Discord 或 OBS 净化麦克风',
		seoTitle: '为 Discord 或 OBS 净化麦克风',
		description: '用 OpenStentor 0.7.0 创建虚拟通道：把 RODECaster Pro 2 的麦克风去掉风扇噪声，合成一个麦克风给 Discord、OBS 或通话使用。',
		summary: '用你选的通道合成一个麦克风，带低切、降噪和其他效果，Discord、OBS 或通话都能选用。',
		lead: `虚拟通道是由 ${COMPATIBLE} 的几个通道合成的一个麦克风。你选择进入的声音、对它的处理以及声音的去向：你的两个麦克风去掉风扇的噪声，再原样加入打击垫，供 Discord 使用。不会往调音台写任何东西，通道本身也不会改变。它是“电脑”页的一个标签页，位于“播放”和“麦克风”之间，见 ${NAME} 0.7.0。`,
		credit: `由 Baptiste Gosselin 为 ${NAME} 0.7.0 撰写，依据项目的文档和代码。效果是用合成的声音测试的。真实的人声在真实的通话里、Windows、macOS 和虚拟线缆都还没有试过。`,
		published: '2026-12-19',
		modified: '2026-12-19',
		sections: [
			{
				id: 'make',
				title: '1. 创建一个',
				blocks: [
					{
						ol: [
							'打开“电脑”，再打开“虚拟通道”标签页，按“创建虚拟通道”。',
							'选一个起点：“我的麦克风（已净化）”（带麦克风的通道进入，低切和降噪已打开）、“麦克风和打击垫”、“全部”（所有通道，不加任何效果）或“空”。',
							'需要的话修改它的“名称”。其他程序会显示这个名称。'
						]
					},
					{ p: '在“通道”页，“人声”下的“为通话净化此麦克风…”按钮会打开同一个标签页，只针对这个麦克风。' }
				]
			},
			{
				id: 'in',
				title: '2. 进入的声音',
				blocks: [
					{ p: '在“进入的声音”下，按键就是调音台的通道，带有各自的颜色和编号：按一个键可以拿出或放回一个通道。没有来源的推子不会显示。每个进入的通道都有它的“… 的电平”，从关到 +10 dB，以及一个按键：' },
					{
						ul: [
							'“效果”：通道经过这些效果；',
							'“原样”：在效果之后加入。这是打击垫、音乐和通话的常用位置，因为降噪会把不是人声的一切当成噪声。'
						]
					},
					{ p: '绕过效果的部分会等待和效果同样长的时间，所以两者保持同步。' }
				]
			},
			{
				id: 'effects',
				title: '3. 对它的处理',
				blocks: [
					{ p: '在“对它的处理”下有八个效果，每个一次，顺序可以用“提前”和“推后”修改。声音按从上到下的顺序经过亮着的按键，再经过混音的总输出及其限幅器。“… 的设置”会打开一个效果的设置：简单模式下有几项，高级模式下全部都有。' },
					{
						table: {
							head: ['效果', '作用'],
							rows: [
								['低切', '去掉隆隆声。'],
								['降噪', '去掉不是人声的声音：风扇、键盘、房间。'],
								['噪声门', '没人说话时关闭声音。'],
								['去齿音', '让“s”和“sh”柔和一些。'],
								['均衡器', '更饱满、更清晰或更明亮。'],
								['压缩器', '让轻声和大声的字词更接近。'],
								['增益', '更大声或更小声。'],
								['限幅器', '永远不超过某个电平。']
							]
						}
					},
					{ p: '打开或关闭效果、移动它或修改设置都是渐变的，所以不会有爆音。亮着的按键旁的读数说明效果此刻去掉了什么。' },
					{ p: '降噪是 [RNNoise](https://gitlab.xiph.org/xiph/rnnoise)，在 Linux、Windows 和 macOS 上完全一样，不需要安装任何东西。它会让声音延迟 20 ms，页面会写明：其他效果不增加延迟。在常用的 90 % 强度下，噪声最多能降低 20 dB；到 100 % 时，人声可能听起来发空。' }
				]
			},
			{
				id: 'out',
				title: '4. 声音的去向',
				blocks: [
					{ p: '在“供其他程序使用的麦克风”下打开开关，Discord、OBS 或通话就可以选这个通道作为麦克风。“在另一个程序中选择这个麦克风：”会显示它的名称，旁边有“复制名称”。' },
					{
						ul: [
							'在 Discord：用户设置，语音和视频，输入设备，然后选显示的名称。',
							'在 OBS：添加音频输入采集，选同一个名称。',
							'当某个程序已经在使用麦克风时，它会列在“声音的去向”下，“在此使用”会把这个通道给它。'
						]
					},
					{ p: '要用于电台或网络，在“广播”里把虚拟通道选为电台或某个输出的“混音”：虚拟通道同时也是“混音”标签页里的一个混音。“在此试听”会在这台电脑上播放它（Linux）：麦克风也在里面，请戴耳机。' }
				]
			},
			{
				id: 'systems',
				title: 'Linux、Windows 和 macOS',
				blocks: [
					{
						ul: [
							'在 Linux 上，麦克风是一个名为“RØDECaster: 通道名称”的来源，OpenStentor 运行期间存在。',
							'Windows 和 macOS 只允许驱动程序添加麦克风，而 OpenStentor 不安装任何驱动。请安装虚拟线缆，Windows 用 [VB-CABLE](https://vb-audio.com/Cable/)，macOS 用 [BlackHole](https://github.com/ExistentialAudio/BlackHole)：OpenStentor 会找到它，出现一个开关，页面会说明在另一个程序里该选哪个麦克风。一根线缆只承载一个通道。',
							'没有线缆时，“广播”的输出仍然会发送这个通道，OBS 也能读取它们。录制调音台不受影响。'
						]
					}
				]
			},
			{
				id: 'others',
				title: '制作麦克风的其他方法',
				blocks: [
					{ p: '标签页底部的“制作麦克风的其他方法”还保留了另外两种。“新的组合来源”由 PipeWire 自己创建：OpenStentor 关闭时它也能用，还能用上更强的降噪 DeepFilterNet，但它没有电平，也没有其他效果，并且要在 PipeWire 重启后才会出现。“将每个通道提供给其他软件”则给每个通道一个自己的麦克风，原样输出。' }
				]
			},
			{
				id: 'checked',
				title: '已检查的内容',
				blocks: [
					{
						ul: [
							'用合成的声音：嘶嘶声下降超过 12 dB，而合成的人声电平保持在 3 dB 以内，延迟就是页面所写的数值，效果的顺序有影响，打开、移动或调整效果都不会在声音里留下台阶。',
							'尚未试过：真实的人声在真实的通话里、Windows、macOS 和虚拟线缆。'
						]
					}
				]
			}
		],
		questions: [
			['它会改变调音台吗？', '不会。不会往调音台写任何东西，通道本身也不会改变。虚拟通道只存在于电脑上，OpenStentor 运行期间才有。'],
			['在 Discord 和 OBS 里能用吗？', '在 Linux 上，麦克风会出现在两者里。在 Windows 和 macOS 上需要虚拟线缆。用它进行真实通话还没有试过。'],
			['为什么打击垫和音乐是“原样”？', '降噪会把不是人声的一切当成噪声：音乐和音效会被削掉。设为“原样”的按键会在效果之后加入。'],
			['降噪会增加延迟吗？', '会，20 ms。页面会写明，而绕过效果的部分等待同样长的时间，所以一切保持同步。']
		]
	},

	detect: {
		slug: 'rodecaster-linux-shibie-budao',
		title: 'Linux 识别不到 RØDECaster 或没有声音怎么办',
		seoTitle: 'Linux 上识别不到 RØDECaster',
		description: 'RODECaster Pro 2 在 Linux 上识别不到或没有声音：用 lsusb 和 wpctl 检查什么，以及该选哪个配置和哪个音频输出。',
		summary: '按顺序做的五项检查，从 USB 接口一直到混音器。',
		lead: `要么电脑看不到调音台，要么看到了，但声音进不去也出不来。从线缆开始，一步步查到混音器。下面的内容都来自一台调音台，一台固件 1.7.7 的 ${COMPATIBLE}，以及它的 PipeWire 图的一次导出。没有试过的地方都会标明。`,
		credit: `作者 Baptiste Gosselin，2026 年 12 月 16 日在一台固件 1.7.7 的 ${COMPATIBLE} 上核对。这里用到的 PipeWire 节点图是在 PipeWire 1.6.12 下导出的。那台电脑的发行版和内核没有记录，所以本页不提它们。`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'checks',
				title: '按顺序检查',
				blocks: [
					{
						table: {
							head: ['检查', '方法', '不通过怎么办'],
							rows: [
								['电脑能在 USB 总线上看到调音台', '`lsusb -d 19f7:`', '[USB 总线](#usb)'],
								['声音系统能看到这块声卡', '`wpctl status`', '[声卡](#card)'],
								['声卡选中了能显示各通道的配置', '声音设置，或 `pavucontrol`', '[配置](#profile)'],
								['应用把声音播放到调音台', '`wpctl status`、`pavucontrol`', '[输出](#output)'],
								['调音台让声音通过', '调音台的屏幕', '[调音台](#console)']
							]
						}
					}
				]
			},
			{
				id: 'usb',
				title: '1. 电脑看得到调音台吗？',
				blocks: [
					{ p: '用调音台的 USB 1 接口连接电脑，等几秒，然后运行：' },
					{ code: 'lsusb -d 19f7:' },
					{ p: '厂商标识始终是 `19f7`，产品标识取决于调音台的 USB 设置。可能出现的标识有：' },
					{
						table: {
							head: ['标识', '含义'],
							rows: [
								['`19f7:0037`', '多轨关闭，标准 USB 1 输入'],
								['`19f7:0092`', '多轨开启（推子前或推子后），标准 USB 1 输入'],
								['`19f7:0078`', '多轨关闭，扩展 USB 1 输入'],
								['`19f7:0094`', '多轨开启（推子前或推子后），扩展 USB 1 输入'],
								['`19f7:0026`', 'USB 2 接口：第二块声卡，不接受命令'],
								['`19f7:0030`', '调音台正在更新固件：别动它']
							]
						}
					},
					{ p: '如果你刚改过 USB 设置，请稍等一下：调音台会从总线上消失，再以另一个标识回来。前四个标识中的任何一个，都说明电脑看到了调音台，线和接口没有问题。`19f7:0026` 说明线接在 USB 2 接口上。据 RØDE 说明，只有 USB 1 提供多轨和存储卡的数据传输，USB 2 是另一块两进两出的声卡（[RØDE：USB 连接](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii)）。' },
					{ p: '如果 `lsusb` 什么都没列出来，说明电脑看不到调音台，声音系统帮不上忙。换一根线、换一个接口，或者换一台电脑试试。损坏的线缆和 USB 集线器没有试过。' }
				]
			},
			{
				id: 'card',
				title: '2. 声音系统看得到这块声卡吗？',
				blocks: [
					{ code: 'wpctl status' },
					{ p: '在这里用的调音台上，声卡名称是“RODECaster Pro II”，使用 `snd_usb_audio` 驱动，并在组件里带着它 USB 模式的标识（`USB19f7:0094`）。' },
					{ p: '如果 `lsusb` 列出了调音台，但 `wpctl status` 没有列出声卡，目前还不知道原因。只试过 PipeWire 1.6.12，在一台电脑上，没有试过单独的 PulseAudio、更旧的 PipeWire 或其他发行版。如果你要求助，请附上 `lsusb -d 19f7:` 和 `wpctl status` 的输出。' }
				]
			},
			{
				id: 'profile',
				title: '3. 声卡选中了能显示各通道的配置吗？',
				blocks: [
					{ p: '这块声卡有三个配置：' },
					{
						ul: [
							'`off`：声卡存在，但不能播放也不能录音。',
							'`HiFi`，显示为“RODECaster Pro II”：PipeWire 为调音台列出 6 个输出和 11 个输入，以它的通道命名。名称来自系统 ALSA 配置里这块声卡的 UCM（use case）文件。',
							'`pro-audio`，名为“Pro Audio”：2 个输出和 2 个输入。它们的端口没有采集。'
						]
					},
					{ p: '在桌面的声音设置里，或者在 `pavucontrol` 的“配置”标签页里选择配置。在终端里，`pactl set-card-profile` 也能做到：声卡名称类似 `alsa_card.usb-R__DE_RODECaster_Pro_II_SERIAL-00`，其中 SERIAL 是你调音台的序列号。这条命令没有在设为 `off` 的声卡上试过。' },
					{ p: '如果你只看到一个立体声的“Analog”或“Digital”设备，可能是系统还不认识调音台的配置，请先更新系统。测试中没有出现过这种情况。' }
				]
			},
			{
				id: 'output',
				title: '4. 应用把声音播放到调音台了吗？',
				blocks: [
					{ p: '在 `HiFi` 配置和扩展输入的多轨模式（`19f7:0094`）下，PipeWire 里有这些输出：' },
					{
						table: {
							head: ['输出', 'RØDE 怎么称呼它'],
							rows: [
								['`RODECaster Pro II System`', 'USB 1 通道（[RØDE：虚拟设备](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices)：“System”）'],
								['`RODECaster Pro II Chat`', 'USB 1 的 Chat 通道'],
								['`RODECaster Pro II Game, Music, Virtual A, Virtual B`', '虚拟设备 Game、Music、A 和 B，某个通道可以把它们作为输入']
							]
						}
					},
					{ p: '如果你系统的默认输出是电脑自己的声卡或耳机，就没有任何声音到达调音台。请在声音设置里，或者 `pavucontrol` 的“输出设备”（Output Devices）标签页里，把输出选为“RODECaster Pro II System”，或者在终端里：' },
					{ code: 'wpctl status\nwpctl set-default ID' },
					{ p: '其中 ID 是 `wpctl status` 显示在输出前面的数字。表里的名称来自导出的数据，但还没有人往这六个输出里逐个播放过声音。' }
				]
			},
			{
				id: 'console',
				title: '5. 调音台让声音通过了吗？',
				blocks: [
					{ p: '从电脑发出的声音，会到达调音台混音器的某个通道。按 RØDE 的说法，Pro II 默认把通道 7 分配给 USB 1，通道 8 分配给 USB 1 Chat，通道 9 分配给 USB 2。请在调音台的屏幕上检查：这个通道存在并且输入是 USB，没有静音，而且你监听的输出（耳机、监听音箱）收得到它。' },
					{ p: '一个输出可以输出 Main Mix、Mix-Minus（混音减法）或自定义混音。USB Chat、USB 2 和 CallMe 默认开启 Mix-Minus：声源不会收到自己送出的声音，这样你通话的对象就不会听到自己。所以一个通道可能看起来没声音，其实并没有故障。' },
					{ p: '这一步在任何电脑上都一样，RØDE 的指南有说明（[通道和输出](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels)）。' }
				]
			},
			{
				id: 'other',
				title: '调音台不再响应',
				blocks: [
					{ p: '如果推子和按键在某个程序控制过调音台之后不再响应，那是另一个问题：它卡死了。见[如何避免调音台卡死](guide:linux#freeze)。' }
				]
			},
			{
				id: 'sources',
				title: '资料来源',
				blocks: [
					{
						ul: [
							'USB ID：项目的协议笔记（`docs/protocol/values.md`，“Models and USB ids”）。',
							'名称、配置和通道：一份匿名化的 Pro II 的 PipeWire 图导出（`pw-dump`），和项目的测试文件放在一起（`crates/computer/tests/fixtures/dynamic.json`）。',
							'调音台的默认设置：RØDE 的用户指南，项目在 2026 年 12 月读到的版本（[通道和输出](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels)、[USB 连接](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii)、[虚拟设备](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices)）。',
							'Linux：[RØDE 关于 Linux 的帮助文章](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers)，其中说明识别和使用都不保证。'
						]
					}
				]
			}
		],
		questions: [
			['我的 RODECaster Pro 2 在 Linux 上识别不到，从哪里查起？', '运行 `lsusb -d 19f7:`。如果它列出了调音台，说明电脑看得到它，问题在声音系统或调音台上。如果什么都没列出，先检查数据线、接口和电脑。'],
			['`lsusb` 显示 19f7:0026，为什么用起来都不对？', '线接在 USB 2 接口上，它只是另一块声卡。换到 USB 1 接口，才有多轨和调音台的数据。'],
			['调音台列出来了，但我听不到声音，怎么办？', '把系统的输出选为“RODECaster Pro II System”，然后在调音台上检查 USB 1 通道已经分配、没有静音，并且送到了你监听的输出。'],
			['试过哪些配置？', '只有一种：PipeWire 1.6.12，加一台固件 1.7.7 的调音台。单独的 PulseAudio、更旧的 PipeWire、其他发行版，以及另外三种 USB 模式，都还没有试过。'],
			['这和调音台卡死是一回事吗？', '不是。调音台卡死，是在某个程序控制过它之后，它的按键不再响应。这里按键是正常的，但电脑看不到调音台，或者没有声音通过。']
		]
	},

	obs: {
		slug: 'rodecaster-obs-duogui-luyin',
		title: '用调音台控制 OBS 完成一场直播',
		seoTitle: '用调音台控制 OBS 完成一场直播',
		description: '用 RODECaster Pro 2 的音效垫切换 OBS 场景，把预览切到播出，点亮正在播出的场景，并用推子调节 OBS 某个输入的音量。适用于 OpenStentor 0.7.0。',
		summary: '用音效垫切换场景，带 Take 键的工作室模式，tally 指示灯，以及能调节 OBS 音量的推子。之后是在 Linux 上让每个推子各占一条音轨。',
		lead: `用 ${NAME} 0.7.0，${COMPATIBLE} 可以当作 OBS 的小型视频切换台：音效垫是场景按钮，有一个音效垫负责把预览切到播出，正在播出的场景对应的音效垫会亮起，推子还可以调节 OBS 某个输入的音量。${NAME} 连接的是 OBS 从 28 版起内置的 WebSocket 服务器，所以 OBS 里不用装任何东西。RØDE 自己的应用不能控制 OBS。本页最后一部分针对 Linux，讲怎样让每个推子各录一条音轨。`,
		credit: `由 Baptiste Gosselin 为 ${NAME} 0.7.0 撰写。发给 OBS 的请求已对照 OBS 32.1.1 的协议核对。对 OBS 的控制还没有在真实的调音台上跑过。多轨部分于 2026 年 12 月 16 日在固件 1.7.7、PipeWire 1.6.12 的 ${COMPATIBLE} 上核对过。`,
		published: '2026-12-16',
		modified: '2026-12-19',
		sections: [
			{
				id: 'server',
				title: '1. 在 OBS 里开启 WebSocket 服务器',
				blocks: [
					{ p: '需要 OBS 28 或更新的版本。服务器本来就在 OBS 里，只是默认关闭。下面的菜单名是 OBS 英文界面的名称。' },
					{
						ol: [
							'在 OBS 里依次打开 Tools、WebSocket Server Settings。',
							'勾选 Enable WebSocket server。端口默认是 4455，除非你改了它。',
							'如果 OBS 和 OpenStentor 在同一台电脑上，密码可设可不设。如果 OBS 在另一台电脑上，请设一个密码。',
							'按 Show Connect Info 按钮会显示地址和密码，可以复制。'
						]
					},
					{ p: '协议见 [obs-websocket 的文档](https://github.com/obsproject/obs-websocket/blob/master/docs/generated/protocol.md)（英文）。' }
				]
			},
			{
				id: 'connect',
				title: '2. 告诉 OpenStentor OBS 在哪里',
				blocks: [
					{
						ol: [
							'打开“OBS”页，在“场景和音效垫”标签页上，第一行“控制 OBS”有一个默认关闭的开关，以及一个“连接”按钮。',
							'按“连接”。在“OBS 地址”里按 `host:port` 的形式填写地址，例如 `192.168.1.20:4455`。留空表示这台电脑，端口 4455。按“应用”。',
							'在“OBS 密码”里填入服务器的密码（如果有），再按“应用”。它保存在只有你能读取的文件里，绝不会进入日志。“忘记密码”会把它删除。',
							'打开“控制 OBS”。'
						]
					},
					{ p: '页面会用文字说明连接的状态。如果 OBS 关闭，OpenStentor 会自己重试，间隔 1、2、4、8 秒，之后每 15 秒一次。它从不等待 OBS，所以界面不会卡住。' }
				]
			},
			{
				id: 'scenes',
				title: '3. 选择组和场景',
				blocks: [
					{ p: '如果你的 pad 是视频打击垫，请直接看[第 7 步](#video)：这一步用不到。对于普通 pad，打开“普通 pad 上的场景”，再选择调音台的一个组，并为你要用的每个 pad 选择一个场景。不会自动分配任何内容；“按 OBS 的顺序填充”会按 OBS 列出的顺序取前几个场景。' },
					{ p: '只有触发 pad 能做到，因为只有触发 pad 会发出 OpenStentor 能回应的消息。页面会说明你指定了场景的 pad 中，哪些是空的，哪些在做别的事。' },
					{
						ul: [
							'“将空 pad 设为触发 pad”会在每个有场景的空位上创建一个触发 pad。它绝不会改动有音效或效果的 pad。',
							'你一选好场景，pad 就会得到它，设置里的 MIDI 绑定也会打开。已经在做别的事的 pad 保持原样，并会被点名。',
							'pad 旁边的“测试”按钮做的事和这个 pad 一样。'
						]
					},
					{ note: '“将空 pad 设为触发 pad”会写入调音台，就像在“音效垫”页选择空 pad 的类型一样。和任何改动一样，请先保存你的设置。' }
				]
			},
			{
				id: 'studio',
				title: '4. 演播室模式、Take pad 和转场',
				blocks: [
					{ p: '在演播室模式下，OBS 在播出场景旁边显示一个预览。演播室模式打开时，场景 pad 把它的场景放进预览，Take pad 把预览送上播出。关闭时，场景 pad 立刻把它的场景送上播出。' },
					{
						ul: [
							'“Take pad”：选择把预览送上播出的 pad。不在演播室模式时 OBS 会拒绝，OpenStentor 会用文字说明。',
							'“转场”：与 OBS 相同、切换或淡入淡出。“与 OBS 相同”不会改动你在 OBS 里选的转场。淡入淡出时，在“渐变时长”里设置它的长度，单位是毫秒。',
							'OpenStentor 按种类找到转场，所以你的转场名称和 OBS 的语言都无关紧要。'
						]
					}
				]
			},
			{
				id: 'tally',
				title: '5. Tally：看到播出的场景',
				blocks: [
					{ p: '在页面上，播出场景的 pad 亮红灯“播出中”，预览中的 pad 亮绿灯“预览”。' },
					{ p: '“按播出的场景点亮 pad”会在调音台上做同样的事：播出的 pad 变红，预览的 pad 变绿。调音台无法调暗 pad，所以其他的保持原来的颜色。默认关闭。你关闭它、OBS 消失或你退出 OpenStentor 时，pad 原来的颜色会恢复；如果 OpenStentor 被强行结束，下次启动时恢复。' }
				]
			},
			{
				id: 'fader',
				title: '6. 控制 OBS 输入音量的推子',
				blocks: [
					{ p: '“虚拟推子上的 OBS 音量”把调音台的每个虚拟推子关联到 OBS 的一个输入。你移动推子时，该输入的音量会跟着变，范围是 -100 到 +26 dB，也就是 OBS 的范围。' },
					{ p: '物理推子绝不会被这样移动，也不会往调音台写任何东西。调音台连接后的最初片刻不会发送任何内容，所以读取推子绝不会让 OBS 动起来。' }
				]
			},
			{
				id: 'video',
				title: '7. 视频打击垫',
				blocks: [
					{ p: '调音台有视频打击垫（Camera、Scene、Media、Overlay、Control），是为 RØDECaster Video 设计的。没有它时，“视频打击垫控制 OBS”（默认关闭）让它们在 OBS 里有了意义：Camera 键和 Scene 键把你选好的场景送上播出，Media 键重启或停止一个媒体源，Overlay 键显示或隐藏一个来源，Control 键则做淡出到黑、取预览或切换。在你选择之前，不会分配任何内容。“按 OBS 的顺序使用场景”会替你完成：摄像机 1 使用第一个场景，摄像机 2 使用第二个。' },
					{
						ul: [
							'“将第 8 组设为视频组”会把第 8 组的空 pad 变成视频打击垫。其他类型的 pad 保持不动。',
							'“在控制台上显示 OBS 名称”会按场景或来源给视频打击垫重命名，你自己命名的除外。',
							'“按当前播出的场景点亮视频打击垫”会像 tally 一样给它们着色。这一项没有测试过，因为视频打击垫没有自己的调色板颜色。'
						]
					}
				]
			},
			{
				id: 'actions',
				title: '8. 用于 OBS 的其他 pad',
				blocks: [
					{ p: '在 pad 的编辑器里，“控制 OBS”下除了场景还有更多：' },
					{
						table: {
							head: ['pad 动作', '作用'],
							rows: [
								['切换 OBS 场景', '把一个场景送上播出。'],
								['在 OBS 中开始或停止录制', '同一个 pad 先开始，再停止。'],
								['在 OBS 中开始或停止直播', '同一个 pad 先开始，再停止。'],
								['在 OBS 中显示或隐藏来源', '在你指定的场景里。显示、隐藏或翻转。'],
								['在 OBS 中静音或取消静音某个来源', 'OBS 的一个音频输入。开、关或翻转。'],
								['保存 OBS 的回放缓存', '必须先在 OBS 里启动回放缓存。'],
								['在 OBS 中截图', '播出场景的 PNG，保存在你的“图片”文件夹里。文件由 OBS 写入，所以它必须运行在这台电脑上。'],
								['启动或停止 OBS 的虚拟摄像头', '同一个 pad 先开始，再停止。']
							]
						}
					},
					{ p: '想一键运行其中几项，可以做一个组合：“OBS”页的“组合”标签页会从 pad、快捷键或它自己那一行运行一串步骤（OBS 场景、静音、混音、录音）。' }
				]
			},
			{
				id: 'dock',
				title: '9. 在 OBS 里使用场景和 pad',
				blocks: [
					{ p: '从 0.8.0 起，应用可以给 OBS 提供一个停靠窗口：窄窄的一栏，显示场景、当前组的 pad 及其颜色、调音台的录音机，以及每个通道的静音键。不用离开 OBS 就能主持节目。' },
					{
						ol: [
							'在应用的“OBS”页打开“OBS 停靠窗口”，然后按“复制”。',
							'在 OBS 里打开“停靠窗口”，再选“自定义浏览器停靠窗口”。',
							'给它起个名字，粘贴地址，点击“应用”。'
						]
					},
					{ p: '停靠窗口只在这台电脑上响应，它的地址里有一个密钥：直播时不要把它露出来。“新地址”会换掉它，并断开已经打开的停靠窗口。在 Linux 的 Wayland 下，OBS 没有浏览器停靠窗口：请改为把地址粘贴到浏览器窗口里。它在 OBS 32.2 里用模拟调音台试过，还没有用真实的试过。' }
				]
			},
			{
				id: 'trouble',
				title: '有东西没有响应时',
				blocks: [
					{
						table: {
							head: ['你看到的', '要检查的'],
							rows: [
								['页面说 OBS 没有响应', 'OBS 已关闭，或者它的服务器没开（第 1 步），或者地址或端口不对。另一台电脑可能需要它的防火墙放行这个端口。'],
								['密码被拒绝', '在“OBS 密码”里重新输入。留空只有在 OBS 服务器没有密码时才行。'],
								['场景不存在', '名称必须是 OBS 显示的名称。从编辑器从 OBS 加载的列表里选，而不是手动输入。'],
								['Take pad 被拒绝', 'OBS 里的演播室模式没有打开。'],
								['pad 没有反应', '它不是触发 pad，MIDI 绑定已关闭，“控制 OBS”已关闭，或者 OpenStentor 没有运行。它只有在 OpenStentor 运行时才起作用。'],
								['pad 不亮', '“按播出的场景点亮 pad”已关闭，或者你在简单模式下。']
							]
						}
					},
					{ p: '问题只会提示一次。在请求成功或设置改变之前不会再次提示。' }
				]
			},
			{
				id: 'checked',
				title: '已经核对了什么',
				blocks: [
					{
						ul: [
							'请求和应答遵循 OBS 32.1.1 的协议。',
							'还没有真实的调音台控制过 OBS。另一台电脑上的 OBS、Flatpak 版 OBS，以及 Windows 和 macOS 上的 OpenStentor 也都没有试过。',
							'场景音效垫、Take、淡入淡出和 tally 还需要在真实的直播里看一看。'
						]
					}
				]
			},
			{
				id: 'console',
				title: 'Linux 上的多轨：把调音台切到多轨模式',
				blocks: [
					{ p: '在调音台的 USB 设置里打开多轨，并选择扩展 USB 1 输入（按 RØDE 的指南，依次进入 Outputs、Multitrack、USB，中文界面为“输出”“多轨”“USB”）。调音台会以另一个 ID 回到 USB 总线上。检查一下：' },
					{ code: 'lsusb -d 19f7:' },
					{ p: '你应该看到 `19f7:0094`，也就是多轨开启、推子前或推子后、使用扩展输入。导出的数据就是在这个模式下得到的。推子前和推子后没有比较过。在另外三种模式（`0037`、`0092`、`0078`）下，设备的名称可能不同。' },
					{ p: 'RØDE 为它在 Windows 和 macOS 上的驱动记录了一个 16 通道的多轨流：混音、四个 XLR 或 TRS 输入、蓝牙、音效垫，然后是 USB Main、USB Chat 和 USB Secondary。RØDE 的发布说明称，从固件 1.7.3 起，多轨按混音器的布局排列。下面这些输入是在固件 1.7.7 上用 PipeWire 采集的，布局和 16 通道那种不一样。' }
				]
			},
			{
				id: 'inputs',
				title: 'Linux 上的多轨：十个输入',
				blocks: [
					{ p: '在声卡的 `HiFi` 配置下，PipeWire 为调音台列出这些立体声输入。USB 通道从 1 开始数；ALSA 把它们叫作 AUX0 到 AUX19。' },
					{
						table: {
							head: ['输入', 'USB 通道', '节点名称的结尾'],
							rows: [
								['`RODECaster Pro II Main`', '1 和 2', '`HiFi__Line15__source`'],
								['`RODECaster Pro II Fader 1`', '3 和 4', '`HiFi__Line12__source`'],
								['`RODECaster Pro II Fader 2`', '5 和 6', '`HiFi__Line10__source`'],
								['`RODECaster Pro II Fader 3`', '7 和 8', '`HiFi__Line8__source`'],
								['`RODECaster Pro II Fader 4`', '9 和 10', '`HiFi__Line6__source`'],
								['`RODECaster Pro II Fader 5`', '11 和 12', '`HiFi__Line5__source`'],
								['`RODECaster Pro II Fader 6`', '13 和 14', '`HiFi__Line4__source`'],
								['`RODECaster Pro II Virtual Fader 1`', '15 和 16', '`HiFi__Line3__source`'],
								['`RODECaster Pro II Virtual Fader 2`', '17 和 18', '`HiFi__Line2__source`'],
								['`RODECaster Pro II Virtual Fader 3`', '19 和 20', '`HiFi__Line1__source`']
							]
						}
					},
					{ p: '另一个输入“RODECaster Pro II Microphone”（`HiFi__Mic__source`）属于 USB 1 的第二个音频接口，和输出“RODECaster Pro II Chat”一起承载通话。节点的完整名称以 `alsa_input.usb-R__DE_RODECaster_Pro_II_` 开头，后面是你的调音台的序列号，应用里显示的名称是第一列里的那个。要列出它们：' },
					{ code: 'wpctl status' },
					{ p: '这些名称来自声卡的配置。还需要依次向每个推子送入信号，确认每一对确实对应同名的推子。' }
				]
			},
			{
				id: 'tracks',
				title: 'Linux 上的多轨：在 OBS 里录制（还没试过）',
				blocks: [
					{ note: 'OBS 还没有在 Linux 上和这台调音台一起运行过，原生版本和 Flatpak 版本都没有。下面的步骤应该可行，但没有人测试过。' },
					{
						ol: [
							'在 OBS 里，为你想要的每个推子添加一个音频输入采集源，输入来自 PipeWire，并按名称选择输入：“RODECaster Pro II Fader 1”，依此类推。',
							'在 OBS 的音频设置里，给每个信号源分配一条音轨，然后选择录制所有这些音轨。具体做法见 OBS 的文档。',
							'把 OBS 设为 48 kHz，这是 RØDE 的技术规格表给出的调音台采样率（24 位）。',
							'每次只给一个推子送信号，录几秒钟，检查每条音轨里是否只有那个推子。'
						]
					},
					{ p: '从 0.7.0 起有更简单的办法：打开“将每个通道提供给其他软件”（“电脑”页面“虚拟通道”标签页的底部）。每个通道会在 OBS 里显示为一个单独的麦克风，名称和应用里一致，例如 `RØDECaster: Alice`，其他设置都不会变动。这部分已写好，但还没试过。' },
					{ p: 'RØDE 也有一页关于 OBS 和多轨的说明，是为 Duo 和它在 Windows 和 macOS 上的驱动写的：[How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671)。' }
				]
			},
			{
				id: 'untried',
				title: '多轨：还没试过的内容',
				blocks: [
					{
						ul: [
							'OBS 本身，原生版本或 Flatpak，以及其他任何录音软件（Ardour、Audacity、Reaper）。',
							'另外三种 USB 模式，以及推子前和推子后的区别。',
							'依次推每个推子，给每一对通道送信号。',
							'PipeWire 1.6.12 以外的版本、只用 PulseAudio 的系统，以及任何其他发行版。'
						]
					},
					{ p: '测试中，录音从来没有让调音台卡死过。会让它卡死的是控制它的程序：见[如何避免](guide:linux#freeze)。如果上面的输入没有出现，请读[识别不到或没有声音](guide:detect)。' }
				]
			},
			{
				id: 'sources',
				title: '资料来源',
				blocks: [
					{
						ul: [
							'名称、配置和通道对：一份匿名化的 Pro II 的 PipeWire 图导出（`pw-dump`），和项目的测试文件放在一起（`crates/computer/tests/fixtures/dynamic.json`）。它是在 `19f7:0094` 模式下用 PipeWire 1.6.12 导出的。',
							'USB ID 和多轨模式：项目的协议笔记（`docs/protocol/values.md`）。',
							'RØDE：[USB 连接用户指南](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii)、[固件发布说明](https://update.rode.com/notes/rcp2/)和调音台的技术规格表。'
						]
					}
				]
			},
		],
		questions: [
			['在 Linux 上能用 OBS 把 RODECaster Pro 2 的每个推子录成单独一条音轨吗？', '应该可以，因为 PipeWire 把每个推子显示为单独的立体声输入，OBS 可以逐个选取。这些输入是在真实调音台上采集的，但 OBS 还没有试过。'],
			['在 Linux 上需要 RØDE 的虚拟设备驱动吗？', '不需要，那个驱动是给 Windows 和 macOS 的。在 Linux 上，输入就是普通的 USB 通道，PipeWire 会自己找到它们。'],
			['为什么我看不到十个输入？', '检查 `lsusb -d 19f7:` 是否显示 `19f7:0094`，也就是多轨开启并使用扩展输入，并检查声卡是否选中了 `HiFi` 配置（[各项检查](guide:detect)）。其他模式没有采集过。'],
			['哪个输入是完整的混音？', '“RODECaster Pro II Main”，也就是调音台的 Main 输出，在 USB 通道 1 和 2 上。'],
			['要在 OBS 里安装什么吗？', '不用。OBS 28 及以上自带 WebSocket 服务器，只需在 Tools、WebSocket Server Settings 里开启。'],
			['OBS 可以在另一台电脑上运行吗？', '地址接受 `host:port` 的格式，所以应该可以。还没有人试过。此时请设置密码，并在防火墙里放行该端口。'],
			['为什么音效垫没有反应？', '只有触发 pad 能控制 OBS，而且 OpenStentor 必须在运行、“控制 OBS”必须开着。[检查清单](#trouble)逐一列出了其他原因。'],
			['RØDE 自己的应用能做到吗？', '不能。RØDE 的应用不能控制 OBS，也没有 Linux 版。']
		]
	},

	phone: {
		slug: 'shouji-pingban-kongzhi-tiaoyintai',
		title: '用手机或平板控制调音台',
		seoTitle: '用手机或平板控制调音台',
		description: '用同一网络里的手机或平板推动推子、按音效垫、开始录音，适用于 OpenStentor 0.7.0：怎样开启、怎样配对、安全方面要知道什么。',
		summary: '一个给你网络里的手机或平板用的页面：推子、静音、音效垫和录音，用 6 位代码配对后使用。',
		lead: `用 ${NAME} 0.7.0，同一网络里的手机或平板可以打开一个页面，推动推子、按音效垫，并开始 ${COMPATIBLE} 的录音。手机上不用装任何东西，Android 和 iOS 都一样。在你开启之前它是关闭的。RØDE 自己的应用没有这样的页面。`,
		credit: `由 Baptiste Gosselin 为 ${NAME} 0.7.0 撰写，依据项目的文档和代码。这个页面还没有在真实的调音台上跑过。`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'on',
				title: '1. 开启',
				blocks: [
					{ p: '在“设置”的“远程控制”下，打开“用手机或平板远程控制”。“设置”随后会显示页面的地址，形如：' },
					{ code: 'http://192.168.1.20:9173/remote' },
					{ p: '冒号后面的数字是端口，除非你在“远程控制端口”里改了它，否则是 9173。这个页面在电脑的所有地址上提供服务，因为手机是另一台设备。OpenStentor 的其余部分仍然只留在这台电脑上。' }
				]
			},
			{
				id: 'pair',
				title: '2. 给手机配对',
				blocks: [
					{
						ol: [
							'在手机的浏览器里打开那个地址。',
							'页面会要求输入代码。输入“设置”里“配对码”下显示的 6 位代码。',
							'手机配对完成。它会在浏览器里保存一把密钥，所以不用再输入代码。'
						]
					},
					{ p: '一个代码只能用一次，有效期 10 分钟。输错 5 次后它就失效，“设置”会显示一个新的。“新代码”可以随时生成一个。' }
				]
			},
			{
				id: 'page',
				title: '页面提供什么',
				blocks: [
					{
						ul: [
							'录音：开始、停止、标记和时间。',
							'九个推子：每个都有静音键和监听键，虚拟推子有滑块，物理推子只显示电平、不能推动。',
							'这一组的音效垫，带着它们的颜色，还有上一组和下一组。只在按住时才播放的音效垫，会在你的手指按着时播放。'
						]
					},
					{ p: '页面跟随手机的浅色或深色外观，并使用应用的语言。适用与应用相同的规则：录音键只在合适的状态下才有效。' }
				]
			},
			{
				id: 'safety',
				title: '安全，用大白话说',
				blocks: [
					{
						ul: [
							'只有同一网络里的设备才能访问这个页面。它不是给互联网用的：不要在路由器上开放这个端口。',
							'设备必须先用代码配对，才能做任何事。最多可以配对 16 台设备。',
							'流量是普通的 HTTP，同一网络里的任何人都能读到。请用你信任的网络，不要用公共 Wi-Fi。',
							'电脑只保存每把密钥的指纹，放在只有你能读的文件里。',
							'已配对的手机只能做页面上显示的事，碰不到 OpenStentor 控制接口的其余部分。'
						]
					},
					{ p: '要忘记这些手机，在“设置”里按“忘记已配对的设备”。这会把它们清掉，并关闭已打开的页面。要全部停下，就把开关关掉：不再有任何监听。' }
				]
			},
			{
				id: 'problems',
				title: '页面打不开时',
				blocks: [
					{
						ul: [
							'OpenStentor 必须在运行，开关必须是开着的。',
							'手机必须在同一网络里。访客 Wi-Fi 往往会把各台设备隔开。',
							'按“设置”显示的样子原样输入地址，用 `http://`，不要用 `https://`。',
							'电脑上的防火墙可能挡住了端口。如果“设置”显示“已开启，未监听”，请在“远程控制端口”里换一个端口。'
						]
					}
				]
			}
		],
		questions: [
			['手机上要装应用吗？', '不用。页面在浏览器里打开，Android 和 iOS 都可以。'],
			['离开家还能用吗？', '不能。它是给和电脑在同一网络里的手机用的，不应该向互联网开放。'],
			['我 Wi-Fi 里的别人能接管调音台吗？', '没有代码不行，而且一个代码只能用一次。但流量没有加密：同一网络里的人可能读到手机发送的内容。请用你信任的网络。'],
			['RØDE 自己的应用能做到吗？', '不能。RØDE 的应用没有给手机或平板用的页面，也没有 Linux 版。']
		]
	},

	radio: {
		slug: 'tuiliu-dao-wangluo-diantai',
		title: '把调音台推流到网络电台',
		seoTitle: '把调音台推流到网络电台',
		description: '用 OpenStentor 0.7.0 从电脑把 RODECaster Pro 2 的混音发送到 Icecast、SHOUTcast 或 AzuraCast：一个地址，一次测试，然后开播。',
		summary: '调音台的混音从电脑发送到 Icecast、SHOUTcast 或 AzuraCast：粘贴一个地址，测试一下，然后开播。',
		lead: `使用 ${NAME} 0.7.0，电脑把 ${COMPATIBLE} 的混音发送到电台服务器：Icecast、SHOUTcast 或 AzuraCast 电台。声音通过 USB 线读取，在电脑上编码，再从电脑发出。没有任何内容经过 RØDE 的云端，没有任何内容写入调音台，你按下“开始直播”之前什么也不会发出。它在“广播”页的“电台”标签页里。`,
		credit: `由 Baptiste Gosselin 为 ${NAME} 0.7.0 撰写。2026 年 12 月 18 日，应用的请求已发送到一台真实的 Icecast 2.4.4 服务器，AzuraCast 电台的读取也与公开演示做了对比。SHOUTcast 还没有在真实服务器上试过，也还没有从真实的调音台直播过完整节目。`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'need',
				title: '你需要什么',
				blocks: [
					{
						ul: [
							'用 USB 连接并打开 USB 音频的调音台。电台发送调音台的主混音，或者你在电脑上做的混音，由你选择。',
							'带有所选格式编码器的 `ffmpeg`：MP3 用 `libmp3lame`，Opus 用 `libopus`，AAC 用 `aac`。在 Fedora 上，`ffmpeg-free` 软件包没有 MP3 编码器：请用 RPM Fusion 的 `ffmpeg`。缺少时，页面会告诉你。',
							'来源密码：Icecast 或 SHOUTcast 服务器的密码，或者 AzuraCast 里 DJ 账户的密码。'
						]
					}
				]
			},
			{
				id: 'simple',
				title: '1. 填写服务器：粘贴地址',
				blocks: [
					{
						ol: [
							'打开“广播”，再打开“电台”标签页。在填写服务器之前，页面会显示“请先在下方填写你的电台服务器。”',
							'在服务器的设置里，“你要推流到哪里？”下选择 AzuraCast、Icecast 或 SHOUTcast。',
							'把电台给你的地址粘贴到“粘贴你拿到的地址”，然后按“填入”。各项会自动填好：类型、地址、端口、挂载点、用户名和密码。按“保存”。'
						]
					},
					{ code: 'icecast://source:password@radio.example:8000/live\nshoutcast://radio.example:8000\nhttps://radio.example/public/my_station' },
					{ p: '第三种是 AzuraCast 电台的地址，设置会切换到 AzuraCast。默认格式是 128 kbit/s 的立体声 MP3：所有服务器都接受，所有播放器都能放。保存后，服务器成为“服务器”列表中的一行，带有它的状态和“编辑”“移除”两个按钮。' }
				]
			},
			{
				id: 'air',
				title: '2. 先测试，再开播',
				blocks: [
					{
						ol: [
							'在服务器的设置里按“测试连接”。应用连上后立刻断开，不会播出任何内容，并用文字说出服务器的回答。对 SHOUTcast，它还会查出服务器是版本 1 还是 2。',
							'在标签页顶部按“开始直播”。页面最上面一行会变成“播出中”，旁边有一个“停止”按钮用来结束。',
							'要结束时按“停止”。退出 OpenStentor 也会停止推流。'
						]
					},
					{ p: '状态用文字显示：正在连接、已直播 1:23（128 kbit/s）、“被拒绝：密码错误”、“被拒绝：挂载点已被占用”，或者“无法连接服务器。8 秒后重试”。有多台服务器时，“仅向 … 开始直播”只让其中一台开播。' }
				]
			},
			{
				id: 'mix',
				title: '3. 选择发送什么',
				blocks: [
					{ p: '在“混音”下（简单模式也有），电台发送调音台的主混音。它也可以改为发送在电脑上做的混音，例如去掉通话通道、把音乐调低一点：“为此新建混音”会新建一个以电台命名的混音并把它送过去，而[“混音”标签页](guide:network#mixes)用来调整它。直播时改变的电平会立刻跟上，不会中断。列表里的所有服务器收到同一个混音。' },
					{ p: '[虚拟通道](guide:virtual)也可以作为电台的混音：你的麦克风，已净化，不含打击垫。' }
				]
			},
			{
				id: 'azuracast',
				title: '4. 使用 AzuraCast',
				blocks: [
					{
						ol: [
							'在 AzuraCast 里，于你的账户下生成一个 API 密钥。把它粘贴到“AzuraCast API 密钥”，并填入面板的“AzuraCast 地址”。它保存在只有你能读取的文件里。',
							'按“查找我的电台”，选择一个电台，再选择你想要其“格式”的挂载点。推流会采用它的格式和码率。',
							'在电台里打开 Streamers/DJs 并添加一个账户。把它的名称和密码填进“DJ 账户名称”和“DJ 密码”：AzuraCast 不允许任何人读回 DJ 密码。连接会走电台的 DJ 端口。'
						]
					}
				]
			},
			{
				id: 'advanced',
				title: '5. 高级模式',
				blocks: [
					{
						ul: [
							'“音频格式”：MP3、Opus 或 AAC，以及“码率”。Opus 在低码率下音质更好，但只有 Icecast 接受它。',
							'“添加另一台服务器”：同时推到多个电台。每种格式和码率只运行一次编码，由所有用到它的目标共享。',
							'“显示正在播放的音效名称”让音效板音效的名称在播放期间取代“节目名称”。“节目名称”在简单模式下也看得到，会作为正在播放的内容发给接受它的服务器。Opus 流没有标题。',
							'“控制台开始录音时开始直播”，默认关闭：推流随调音台的录音机开始，也随它结束。'
						]
					}
				]
			},
			{
				id: 'breaks',
				title: '连接断开时',
				blocks: [
					{ p: '失去服务器的目标会在 2、4、8、16 秒后重试，之后每 30 秒一次。密码错误或格式被拒绝不会重试：页面会显示出来，由你修正。如果调音台消失或 `ffmpeg` 停止，一切都会停止，页面会说明原因。' }
				]
			},
			{
				id: 'safety',
				title: '密码',
				blocks: [
					{
						ul: [
							'密码和 AzuraCast 密钥保存在只有你能读取的文件里，绝不会出现在日志或错误信息中。',
							'OpenStentor 不对连接电台服务器的数据加密。除非你通过隧道连接，发往互联网上服务器的密码是以明文传输的。不支持 Icecast 的 TLS 端口。',
							'AzuraCast 密钥会发往你填写的地址：最好使用 `https://` 地址。'
						]
					}
				]
			},
			{
				id: 'systems',
				title: 'Linux、Windows 和 macOS',
				blocks: [
					{ p: '电台在三个系统上的工作方式相同：Linux 通过 PipeWire 读取调音台，Windows 和 macOS 通过调音台的声音设备读取，已经写好，但还没有在那里试过。如果调音台以 44.1 kHz 运行，编码器会跟随它的采样率。在 macOS 上，第一次读取会等待使用麦克风的权限。' }
				]
			},
			{
				id: 'checked',
				title: '已检查的内容',
				blocks: [
					{
						ul: [
							'2026 年 12 月 18 日，对照 Icecast 2.4.4：来源连接、已被占用的挂载点被拒绝、错误密码被拒绝、2.4 之前服务器的旧方法，以及标题的发送。',
							'AzuraCast 电台列表，与公开演示的列表做了对比。',
							'尚未试过：SHOUTcast 1 和 2 的真实服务器、从真实调音台直播完整节目，以及 Windows 和 macOS 上的电台。'
						]
					}
				]
			}
		],
		questions: [
			['声音会经过 RØDE 的云端吗？', '不会。声音通过 USB 线读取，在电脑上编码，直接发送到你的电台服务器。'],
			['为什么 Fedora 上没有 MP3？', 'Fedora 的 `ffmpeg-free` 软件包没有 MP3 编码器。请安装 RPM Fusion 的 `ffmpeg`，或者在服务器是 Icecast 时选择 Opus。'],
			['可以同时推流到两个电台吗？', '可以，在高级模式用“添加另一台服务器”。格式和码率相同的两台服务器只需要一次编码。'],
			['可以不让通话进入推流吗？', '可以。做一个不含通话通道的[电脑混音](guide:network#mixes)，然后在“混音”下选择它。']
		]
	},

	network: {
		slug: 'juyuwang-gongxiang-shengyin',
		title: '在局域网里共享调音台的声音',
		seoTitle: '在局域网里共享调音台的声音',
		description: '用 OpenStentor 0.7.0 在同一网络的手机、电视或 VLC 上收听 RODECaster Pro 2，或者通过 RTSP 或 NDI 把它送到控制室。',
		summary: '给家里每台设备的收听链接，为特定场合做的混音，以及给控制室的低延迟流：RTP、RTSP、NDI。',
		lead: `使用 ${NAME} 0.7.0，电脑把 ${COMPATIBLE} 的声音共享给网络里的其他设备：手机、电视、另一台电脑、控制室。一切默认关闭，没有任何内容发到互联网，也没有任何内容写入调音台。它在“广播”页的“本地网络”标签页里：每种收听方式一行，有它的开关、打开后做什么以及对谁、用文字显示的状态、它的地址和“复制地址”。`,
		credit: `由 Baptiste Gosselin 为 ${NAME} 0.7.0 撰写，依据项目的文档和代码。本页的内容都还没有用真实的调音台试过，NDI 输出也还没有在任何地方试过。`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'listen',
				title: '1. 在手机或 VLC 上收听',
				blocks: [
					{
						ol: [
							'打开“广播”，再打开“本地网络”标签页，打开“在浏览器或 VLC 中收听”这一行。',
							'在这一行按“设置”，选择“音质”：正常（128 kbit/s 的 MP3）、高（320 kbit/s 的 MP3）或无损（FLAC）。',
							'按“复制地址”，在另一台设备上打开它。'
						]
					},
					{ code: 'http://192.168.1.20:9174/listen' },
					{ p: '浏览器、VLC、mpv、Kodi 或电视都能播放，大约落后一秒。不带 `/listen` 时，这个地址会打开一个带播放器的页面，并给出 VLC 和 OBS 的步骤。在 OBS 里：添加媒体源，取消勾选本地文件，粘贴地址。这一行会显示有多少人在听：“已开启，3 位听众”。' },
					{ p: 'MP3、Opus、AAC 和 FLAC 需要 `ffmpeg`；缺少时页面会告诉你怎么安装。第一次时 Windows 会问是否放行应用：只允许专用网络。' }
				]
			},
			{
				id: 'who',
				title: '2. 选择谁能收听',
				blocks: [
					{
						ul: [
							'默认是网络上的任何人：“网络上的任何人”。来自互联网的地址永远得不到回应。',
							'“私密链接”会在地址里加一个随机密钥：没有它就听不到任何声音。“生成新的私密链接”会换一个，旧地址随即失效。',
							'在高级模式下：“用户名和密码”，以及“仅限这些地址”，即一个地址或地址段的列表。'
						]
					},
					{ p: '拒绝时永远不会说是哪项检查没通过。只有在收听没有密钥、没有密码、没有列表时，手机遥控页才会提供“收听混音”。' }
				]
			},
			{
				id: 'mixes',
				title: '3. 发送在电脑上做的混音',
				blocks: [
					{ p: '发出去的不一定是调音台的混音。“广播”页的“混音”标签页用多轨通道做单独的混音，只发送需要的内容，把一些通道留在外面。它不是调音台自己的“混音”页：不会往那里写任何东西。' },
					{
						ol: [
							'在“混音”标签页按“添加混音”，给它一个“名称”，例如“电台”。',
							'调音台的每个通道在混音台上有一条通道条，名称和应用里一样。通道在混音里时，通道条的按键亮着；按它会把通道拿出或放回。推它的推子调电平；每个通道和混音都有一个电平表跟随。',
							'在某个输出的设置里，在“混音”下选择这个混音。“为此新建混音”一步做完这两件事：新建一个以输出命名的混音，并把它送过去。'
						]
					},
					{ p: '在高级模式下，每条通道条还有声像，混音还有一个通道的效果（增益、低、中和高、高通滤波器、压缩器）、“延迟（毫秒）”、单声道或立体声的“输出”，以及 -1 dBFS 的“限幅器”，最好保持打开。“在此试听”会在这台电脑上播放混音（Linux）：麦克风也在里面，请戴耳机。移动的电平约十毫秒内就能跟上，不会中断输出。只有在单声道和立体声之间切换，或删除混音，才会重新启动发送它的部分。' }
				]
			},
			{
				id: 'channels',
				title: '4. 高级模式：发送多个通道',
				blocks: [
					{ p: '“发送的内容”还提供“主混音和推子 1 到 8”，或“其他通道列表”，用逗号写：`main,fader-1,fader-2`。能通过多少通道取决于输出：' },
					{
						table: {
							head: ['输出', '通道'],
							rows: [
								['MP3 或 AAC 收听', '最多 2 个'],
								['Opus 或 FLAC 收听', '最多 8 个'],
								['WAV 收听', '和列表一样多'],
								['低延迟流', '最多 64 个，AES67 接收器建议 8 个'],
								['RTSP 和 NDI', '和列表一样多']
							]
						}
					},
					{ p: '通道名称会写进流的描述里，但大多数播放器会忽略它们。' }
				]
			},
			{
				id: 'rtp',
				title: '5. 给 VLC 和 PipeWire 的低延迟流',
				blocks: [
					{ p: '“适用于 VLC 和 Linux 的低延迟”这一行把未压缩的声音发到一个组播组，比调音台落后约 100 ms，并每 5 秒宣告一次。PipeWire 能在另一台监听这些宣告的电脑上找到它。' },
					{ p: 'VLC 不能通过 `rtp://` 地址打开这个流。三种办法，流运行时会显示在这一行里：' },
					{
						ul: [
							'在 VLC 里：播放列表，局域网，网络流（SAP）。',
							'“保存供 VLC 使用的文件”会把 `OpenStentor.sdp` 写进你的“下载”文件夹。在 VLC 里：媒体，打开文件，选择它。',
							'当“在浏览器或 VLC 中收听”也开着时，“在 VLC 中打开”是一个地址，粘贴到“打开网络串流”里即可。它的保护和其他 HTTP 地址相同。'
						]
					},
					{ note: '组播流无法保护：整个网络都能收到它。在这一行的设置里，“仅一台电脑（私密）”会把它发给单一地址，并且不宣告。' }
				]
			},
			{
				id: 'rtsp',
				title: '6. 给控制室的 RTSP 流',
				blocks: [
					{ p: '“用于 VLC 和 OBS”这一行给出一个地址，VLC、ffplay 和 OBS 的媒体源（取消勾选本地文件）都能打开。声音未压缩，比调音台晚约 100 ms 到达，同时最多 8 个播放器收听，上限 64 个。在高级模式下可以修改端口和路径。' },
					{ code: 'rtsp://192.168.1.20:8554/mix' },
					{ p: '当网络屏蔽 UDP 时，让播放器改用 TCP，例如 `vlc --rtsp-tcp rtsp://192.168.1.20:8554/mix`。“仅限这些地址”和“用户名和密码”也保护 RTSP，但那里的密码以明文传输，也没有私密链接。' }
				]
			},
			{
				id: 'ndi',
				title: '7. 给控制室的 NDI® 声音（尚未试过）',
				blocks: [
					{ p: '“用于视频软件”这一行会让调音台出现在网络里的 NDI 软件中：带 NDI 插件的 OBS、vMix、NDI Studio Monitor。来源名是电脑名加上你在高级模式里选的“NDI 源的名称”，例如“STUDIO (OpenStentor)”。' },
					{
						ul: [
							'它需要 GStreamer、它的 NDI 插件（部分发行版里叫 `gst-plugin-ndi`）和从 ndi.video 安装的 NDI 运行库。OpenStentor 从不附带 NDI 的库。',
							'缺少某个部分时，页面会说是哪个，开关保持关闭。',
							'NDI 不能用密码保护。'
						]
					},
					{ note: '这个输出是根据 GStreamer 插件的文档写的，没有 NDI 插件可以试用。NDI® 是 Vizrt NDI AB 的注册商标。' }
				]
			},
			{
				id: 'systems',
				title: 'Linux、Windows 和 macOS',
				blocks: [
					{ p: '在 Linux 和带 PipeWire 的 BSD 上，一切都能用。在 Windows 和 macOS 上，调音台通过它的声音设备读取，所有输出共用一个流：已经写好，但还没有在那里试过。网络输出、在电脑上做的混音和对讲需要调音台运行在 48 kHz，运行在 44.1 kHz 时它们会说明这一点。在 macOS 上，第一次读取会等待使用麦克风的权限。“在此试听”目前只有 Linux 有。' }
				]
			},
			{
				id: 'checked',
				title: '已检查的内容',
				blocks: [
					{
						ul: [
							'本页的内容都还没有在真实的调音台上运行过。',
							'还要用真实播放器确认：VLC、ffplay 和 OBS 里的 RTSP 字段、VLC 读取的宣告和供 VLC 使用的文件、每种格式的 `ffmpeg` 设置，以及用真实插件测试 NDI 输出。'
						]
					}
				]
			}
		],
		questions: [
			['手机上需要装应用吗？', '不需要。地址在浏览器里打开，Android 和 iOS 都可以。'],
			['声音会发到互联网吗？', '不会。一切都留在局域网内。不要在路由器上开放这些端口。'],
			['会有多大延迟？', '在浏览器里收听约一秒，低延迟流、RTSP 和 NDI 约 100 ms，[对讲](guide:intercom)约二十毫秒。'],
			['可以不发送某个通道吗？', '可以。做一个不含该通道的[电脑混音](#mixes)，然后在“混音”下选择它。']
		]
	},

	intercom: {
		slug: 'duijiang-daobojian-tonghua',
		title: '通过对讲与控制室通话',
		seoTitle: '通过对讲与控制室通话',
		description: '用 OpenStentor 0.7.0，通过 VBAN 让 RODECaster Pro 2 与控制室或另一台电脑双向通话：Voicemeeter 或手机应用。',
		summary: '调音台的声音送到控制室，控制室的声音出现在调音台的一个通道上，延迟约二十毫秒，使用 VBAN。',
		lead: `使用 ${NAME} 0.7.0，${COMPATIBLE} 和控制室可以在局域网里双向通话，延迟约二十毫秒。对讲使用 VBAN，也就是 Voicemeeter 及其手机应用的协议，在两台装有 ${NAME} 的电脑之间同样可用。它在“广播”页的“本地网络”标签页里，有两行：“与另一个房间的人通话”和“收听另一个房间的人”。`,
		credit: `由 Baptiste Gosselin 为 ${NAME} 0.7.0 撰写。VBAN 的头部在 2026 年 12 月 18 日与 VB-Audio 的规范第 13 版做了对比。与 Voicemeeter 和 VBAN 应用的通话还没有试过，对讲与真实调音台的配合也没有试过。`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'send',
				title: '1. 把声音发给控制室',
				blocks: [
					{
						ol: [
							'打开“广播”，再打开“本地网络”标签页，找到“与另一个房间的人通话”这一行。',
							'在这一行按“设置”，填入“另一台电脑的地址”。没有地址就不会发送任何内容，互联网上的地址会被拒绝。',
							'打开这一行。它的状态会说明发往哪里：“已开启，正在发送到 …”。'
						]
					},
					{ p: '在高级模式下，给出 1 到 16 个字符的“流名称”：对方必须期待同一个名称。“发送的内容”默认是立体声混音。它可以是一组通道，也可以是[在电脑上做的混音](guide:network#mixes)，例如不含音乐的控制室返送。' }
				]
			},
			{
				id: 'receive',
				title: '2. 在调音台里听到控制室',
				blocks: [
					{
						ol: [
							'在“收听另一个房间的人”这一行按“设置”，选择“控制台通道”：默认是 Chat。控制室的声音于是在调音台上有自己的推子。',
							'“接受来自这些地址的流”：为空时，只接受另一行里填的地址。',
							'打开这一行。它会显示到达内容的电平：“已开启，电平 … dB”或“已开启，等待声音”。'
						]
					},
					{ p: '在高级模式下，“要播放的流的名称”就是控制室发送的名称；如果声音有噼啪声，可以提高“缓冲（毫秒）”：默认 20，范围 5 到 500。只播放 48 kHz，一秒钟没有内容到达时，播放会自行关闭。在 Linux 上，它从不改变默认输出或其他流。' }
				]
			},
			{
				id: 'other',
				title: '3. 另一端',
				blocks: [
					{
						ul: [
							'用 Voicemeeter（Windows）：在它的 VBAN 窗口里，设一个传入流，地址是这台电脑的地址、名称是你发送的名称；再设一个传出流发往这台电脑，名称是你播放的名称，采样率 48 kHz。',
							'用手机上的 VBAN 应用：同样的两个名称、同样的两个地址。',
							'用另一台装有 OpenStentor 的电脑：同样的设置，名称互换。'
						]
					}
				]
			},
			{
				id: 'protect',
				title: '对讲靠什么保护',
				blocks: [
					{ p: 'VBAN 没有密码，也没有加密。接受地址的列表和流名称是仅有的保护，而且在局域网里发送方的地址可以伪造：请把对讲留在你信任的网络里。' }
				]
			},
			{
				id: 'systems',
				title: 'Linux、Windows 和 macOS',
				blocks: [
					{ p: '在 Linux 上，声音由 `pw-cat` 播放进调音台。在 Windows 和 macOS 上，它被播放到名称里带有该通道名称的调音台声音输出（Chat、System、Game、Music、Virtual A、Virtual B）；没有匹配的，页面会列出它看到的输出。两者都已写好，还没有在那里试过，并且需要调音台运行在 48 kHz。' }
				]
			},
			{
				id: 'checked',
				title: '已检查的内容',
				blocks: [
					{
						ul: [
							'数据包的头部，与 VBAN 规范第 13 版做了对比：28 字节，采样率按规范的顺序，每个包最多 256 个采样和 1436 字节，端口 6980。',
							'尚未试过：Voicemeeter、手机应用，以及对讲与真实调音台的配合。'
						]
					}
				]
			}
		],
		questions: [
			['会有多大延迟？', '在局域网里约二十毫秒，再加上你选的缓冲。'],
			['需要 Voicemeeter 吗？', '不需要。任何 VBAN 软件都行，手机应用或另一台装有 OpenStentor 的电脑。'],
			['可以通过互联网使用吗？', '不可以。互联网上的地址会被拒绝，而且 VBAN 既没有密码也没有加密。'],
			['为什么控制室的声音有噼啪声？', '网络跟不上。在高级模式下提高“缓冲（毫秒）”，例如调到 40。']
		]
	},

	guest: {
		slug: 'yaoqing-yuancheng-jiabin',
		title: '邀请远程嘉宾加入你的节目',
		seoTitle: '邀请远程嘉宾加入你的节目',
		description: '用 OpenStentor 0.7.0，通过 VDO.Ninja 链接，或借助 Discord、Zoom，无需账号，把远程嘉宾接入 RODECaster Pro 2。一步一步来。',
		summary: '给嘉宾的链接、他在 Chat 通道上的声音，以及他能听到除自己以外所有人的返送。用 VDO.Ninja 或你自己的通话应用。',
		lead: `使用 ${NAME} 0.7.0，嘉宾用一个简单的链接就能从浏览器加入，不需要账号，也不需要安装任何东西，他的声音会出现在调音台的 Chat 通道上。“广播”页的“嘉宾”标签页用 VDO.Ninja（一个免费的开源服务）生成链接，或者让你使用自己选的通话应用。不使用 CallMe，也不使用 RØDE 的云端。`,
		credit: `由 Baptiste Gosselin 为 ${NAME} 0.7.0 撰写，依据项目的文档和代码。链接遵循 VDO.Ninja 的文档。这个标签页还没有用真实的调音台试过。`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'invite',
				title: '1. 给他发一个链接',
				blocks: [
					{
						ol: [
							'打开“广播”，再打开“嘉宾”标签页，按“邀请嘉宾”。会生成一个随机名称为 20 个字符的房间。',
							'用“复制”复制“给嘉宾的链接”，在消息里发给他。“链接已复制”表示成功。',
							'你自己的链接会在你的浏览器里打开。允许它使用麦克风。'
						]
					},
					{ p: '嘉宾只需要链接：不需要账号，也不需要安装任何东西。没有二维码。' }
				]
			},
			{
				id: 'console',
				title: '2. 把通话发送到调音台',
				blocks: [
					{
						ol: [
							'你的浏览器一开始播放声音，就会出现在“把通话发送到调音台”下面。如果有多个浏览器在播放，选带有你链接的那个。',
							'按“用于通话”。',
							'结束时按“停止”：被替换的设置会恢复。'
						]
					},
					{ p: '浏览器随后在 Chat 通道上播放，嘉宾在调音台上和其他声音一样能听到。它收听的是 USB 1 chat 返送，里面是除嘉宾以外的所有声音：他能听到除自己以外的所有人。不会移动任何其他应用。' },
					{ note: '调音台必须处于动态多轨模式，和声音路由的其他部分一样。电脑页的“检查”标签页会告诉你怎么做。' }
				]
			},
			{
				id: 'own',
				title: '使用你自己的通话应用',
				blocks: [
					{ p: '“用你自己的应用通话”会列出有声音的应用：Discord、Zoom、Jitsi，或者通过蓝牙连接的手机。选你自己的，然后按“用于通话”。OpenStentor 只做上面的路由；通话仍在那个应用里进行。' }
				]
			},
			{
				id: 'terminal',
				title: '从终端使用',
				blocks: [
					{ code: 'openstentor guest invite\nopenstentor guest invite --no-open' },
					{ p: '第一条命令先输出嘉宾的链接，再输出你的，并打开你的。第二条只输出它们。' }
				]
			},
			{
				id: 'privacy',
				title: '哪些内容保持私密',
				blocks: [
					{
						ul: [
							'声音在浏览器之间直接传输。VDO.Ninja 的服务器只帮助两个浏览器找到对方，并在没有直连路径时转发声音。',
							'房间名称是唯一的秘密：拿到链接的人都能进入。只把它给你的嘉宾，需要更换时按“新房间”。',
							'不使用 CallMe，不使用 RØDE 的云端，也不需要任何注册。'
						]
					}
				]
			},
			{
				id: 'checked',
				title: '已检查的内容',
				blocks: [
					{
						ul: [
							'链接的参数（`room`、`director`、`showdirector`、`audioonly`、`novideo`）都是 VDO.Ninja 文档里写的。',
							'尚未试过：这个标签页与真实调音台的配合、到 Chat 和 USB 1 chat 的路由，以及一次完整的通话。'
						]
					}
				]
			}
		],
		questions: [
			['嘉宾需要安装什么吗？', '不需要。一个较新的浏览器和链接就够了。'],
			['需要 VDO.Ninja 账号吗？', '不需要。VDO.Ninja 不要求你或嘉宾注册账号。'],
			['为什么嘉宾会听到回声？', '他的浏览器没有在收听 USB 1 chat。“用于通话”会为所选应用设置好；请确认选的是带有你链接的那个浏览器。'],
			['可以改用 Discord 吗？', '可以。在“用你自己的应用通话”下选择 Discord：声音同样会出现在 Chat 上。']
		]
	},
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Linux 上的 RØDECaster Pro II 指南' };
