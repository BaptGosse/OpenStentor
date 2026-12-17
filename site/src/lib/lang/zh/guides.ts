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
		modified: '2026-12-16',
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
							'它还可以播放拷好的录音，并用 ffmpeg 把音轨导出为 FLAC 或 MP3。'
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
		modified: '2026-12-17',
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
					{ p: '“电脑”页面为调音台的每个输出各设一列，颜色与它的推子一致。每个已打开的应用在这里有一张卡片，上面有音量和静音。把卡片拖到另一列，或者使用它的菜单。选择“总是在这里”后，下次应用会回到同一个推子上。如果某个应用坚持用自己的设备，它的卡片会说明，并告诉你该改哪个设置。' },
					{ note: `移动应用这一步，还没有在真实的 ${COMPATIBLE} 上检验过。OpenStentor 在你要求之前不会移动任何东西。` }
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
		title: 'OBS 分轨录制：每个推子单独一条音轨',
		seoTitle: 'OBS 分轨录制 RØDECaster 推子',
		description: '在 Linux 上用 PipeWire 和 OBS 把 RODECaster Pro 2 的每个推子录成单独的音轨：该选哪种 USB 模式，以及调音台的十个输入。',
		summary: '调音台在 PipeWire 里的十个立体声输入，以及怎样把它们接到 OBS。OBS 这部分还没有试过。',
		lead: `在 Windows 和 macOS 上，RØDE 的驱动会把 ${COMPATIBLE} 的每个推子作为单独的输入交给 OBS。在 Linux 上，PipeWire 不需要驱动就能做到：每个推子是一个立体声输入。这里给出的名称和 USB 通道是在真实调音台上采集的，但 OBS 还没有用它们试过。`,
		credit: `作者 Baptiste Gosselin，2026 年 12 月 16 日在一台固件 1.7.7 的 ${COMPATIBLE} 上核对。这里用到的 PipeWire 节点图是在 PipeWire 1.6.12 下导出的。那台电脑的发行版和内核没有记录，所以本页不提它们。`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'console',
				title: '1. 让调音台进入多轨模式',
				blocks: [
					{ p: '在调音台的 USB 设置里打开多轨，并选择扩展 USB 1 输入（按 RØDE 的指南，依次进入 Outputs、Multitrack、USB，中文界面为“输出”“多轨”“USB”）。调音台会以另一个 ID 回到 USB 总线上。检查一下：' },
					{ code: 'lsusb -d 19f7:' },
					{ p: '你应该看到 `19f7:0094`，也就是多轨开启、推子前或推子后、使用扩展输入。导出的数据就是在这个模式下得到的。推子前和推子后没有比较过。在另外三种模式（`0037`、`0092`、`0078`）下，设备的名称可能不同。' },
					{ p: 'RØDE 为它在 Windows 和 macOS 上的驱动记录了一个 16 通道的多轨流：混音、四个 XLR 或 TRS 输入、蓝牙、音效垫，然后是 USB Main、USB Chat 和 USB Secondary。RØDE 的发布说明称，从固件 1.7.3 起，多轨按混音器的布局排列。下面这些输入是在固件 1.7.7 上用 PipeWire 采集的，布局和 16 通道那种不一样。' }
				]
			},
			{
				id: 'inputs',
				title: '2. 十个输入',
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
				id: 'obs',
				title: '3. 在 OBS 里（尚未试过）',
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
					{ p: 'RØDE 也有一页关于 OBS 和多轨的说明，是为 Duo 和它在 Windows 和 macOS 上的驱动写的：[How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671)。' }
				]
			},
			{
				id: 'untried',
				title: '没有试过的部分',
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
			}
		],
		questions: [
			['在 Linux 上能用 OBS 把 RODECaster Pro 2 的每个推子录成单独一条音轨吗？', '应该可以，因为 PipeWire 把每个推子显示为单独的立体声输入，OBS 可以逐个选取。这些输入是在真实调音台上采集的，但 OBS 还没有试过。'],
			['在 Linux 上需要 RØDE 的虚拟设备驱动吗？', '不需要，那个驱动是给 Windows 和 macOS 的。在 Linux 上，输入就是普通的 USB 通道，PipeWire 会自己找到它们。'],
			['为什么我看不到十个输入？', '检查 `lsusb -d 19f7:` 是否显示 `19f7:0094`，也就是多轨开启并使用扩展输入，并检查声卡是否选中了 `HiFi` 配置（[各项检查](guide:detect)）。其他模式没有采集过。'],
			['哪个输入是完整的混音？', '“RODECaster Pro II Main”，也就是调音台的 Main 输出，在 USB 通道 1 和 2 上。']
		]
	}
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Linux 上的 RØDECaster Pro II 指南' };
