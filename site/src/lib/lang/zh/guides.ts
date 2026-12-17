import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { GuidesBundle, Library, Words } from '../types.ts';

const PARAMETER = 'usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400';

export const WORDS: Words = {
	guides: '指南',
	guidesIntro: `每篇都很短，只回答一个在电脑上使用 ${COMPATIBLE} 的问题。不管你装不装 ${NAME}，都用得上。`,
	home: '首页',
	onThisPage: '本页内容',
	questions: '常见问题',
	related: '相关阅读',
	checkedOn: '最后核对：{date}。',
	independence: `${NAME} 是独立项目，与 RØDE Microphones 没有任何关联或隶属关系，未获得其认可，也不由其提供支持。RØDE 和 RØDECaster 是其所有者的商标，在此仅用于说明本软件适用于哪款设备。`,
	more: '其他内容',
	moreText: '安装和自动化见帮助页面。每项功能及其状态见功能列表。',
	status: `${NAME} 仍在开发中，各项功能正在真实的 ${COMPATIBLE} 上检验：每个页面都会说明进展到哪一步。`,
	back: '全部指南'
};

export const LIBRARY: Library = {
	linux: {
		slug: 'rodecaster-linux-shiyong',
		title: `在 Linux 上使用 ${COMPATIBLE}`,
		seoTitle: '在 Linux 上使用 RØDECaster',
		description: '罗德 RODECaster Pro 2 能在 Linux 上用吗？哪些功能免驱可用，每种 USB 模式对应哪些 PipeWire 通道，以及如何避免调音台卡死。',
		summary: '不装任何软件就能用的功能、USB 模式、PipeWire 里的多轨，以及卡死问题和解决办法。',
		lead: `先说结论：声音和存储卡都能用，但 RØDE（国内常译作罗德）自家的应用没有 Linux 版。调音台接上电脑后，就是一块普通的 USB 声卡；它的 microSD 卡也只是普通的 exFAT 磁盘。RØDECaster App 只有 Windows 和 macOS 版，RØDE 也说官方不支持 Linux。本页讲现在能做什么，以及要留意什么。内容依据一台固件为 1.7.7 的调音台和 PipeWire 写成。`,
		published: '2026-12-16',
		modified: '2026-12-16',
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
								['推子、混音、效果、音效垫和录到存储卡', '在调音台本机上完成，有没有电脑都行'],
								['把录音拷到电脑', '能用：[三种方法](guide:recordings)'],
								['把声音放到音效垫上', 'Windows 和 macOS 上用 RØDE 的应用。Linux 上见：[做法](guide:pads)'],
								['让每个应用走各自的推子', '通过 PipeWire 实现：[做法](guide:faders)'],
								['在电脑上改设置', `RØDE 没有 Linux 版应用。${NAME} 覆盖其中一部分：[功能列表](features)`],
								['避免调音台卡死', '需要设置一个内核参数：[见下文](#freeze)']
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
							'**调音台本机上的一切。** 推子、静音、混音、效果、SMART pads（音效垫）和录到存储卡，都不依赖电脑。',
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
							'**虚拟设备。** 在 Windows 和 macOS 上，RØDE 的驱动会额外提供 Game、Music、A 和 B 这些独立输出。在 Linux 上不需要驱动，这些额外的输出就是普通的 USB 通道：[看看怎么用](guide:faders)。',
							`**固件更新。** 通过 RØDE 的应用进行。${NAME} 不更新固件。`
						]
					},
					{ p: `${NAME} 是一款免费开源的应用，能补上其中一部分，首先支持 Linux。[功能列表](features)逐行说明它能做什么，哪些目前只在测试中能用，哪些留给调音台自己。` }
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
								['多轨关闭，标准 USB 1 输入', '`19f7:0037`', '立体声混音。这个模式的数据我们还没有采集。'],
								['多轨开启（推子前或推子后），标准 USB 1 输入', '`19f7:0092`', '多轨输入。这个模式的数据我们还没有采集。'],
								['多轨关闭，扩展 USB 1 输入', '`19f7:0078`', '这个模式的数据我们还没有采集。'],
								['多轨开启，扩展 USB 1 输入', '`19f7:0094`', '数据采集自真实的调音台：[各个通道](#multitrack)。'],
								['USB 2 接口', '`19f7:0026`', '第二块声卡。它不接受命令。'],
								['固件更新', '`19f7:0030`', '调音台正在更新：别动它。']
							]
						}
					},
					{ p: '按 RØDE 的指南，多轨在调音台的设置里开启，依次进入 Outputs、Multitrack、USB（中文界面为“输出”“多轨”“USB”）。切换模式时，调音台会先从 USB 总线上消失，再以另一个 ID 回来：等几秒钟。' }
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
				title: '调音台卡死的原因和预防',
				blocks: [
					{ p: `在我们的测试里，播放声音和读取存储卡从未引起卡死。卡死来自与调音台控制接口通信的程序，${NAME} 以及任何在电脑上设置调音台的工具都属于这一类。这类程序打开一个会话之后，调音台会把每一次变化（推动了推子、按下了静音）报告出来，并等着电脑读走。如果没有任何东西再去读，比如程序被关闭或崩溃了，调音台就会一直等下去：推子和按键不再响应，直到你重启它。` },
					{ p: '解决办法是让这个接口一直有程序在读。Linux 自己就能做到，只需一个内核参数 `HID_QUIRK_ALWAYS_POLL`。对于 Pro II，下面这一行涵盖上表的四种 USB 模式：' },
					{ code: PARAMETER },
					{
						ul: [
							'Fedora 以及其他带 grubby 的系统：`sudo grubby --update-kernel=ALL --args="…"`，参数用上面那一行。',
							'其他使用 GRUB 的系统：把它加到 `GRUB_CMDLINE_LINUX` 里（在 `/etc/default/grub` 中），然后运行 `update-grub` 或 `grub2-mkconfig`。',
							'systemd-boot：加到 `/etc/kernel/cmdline`，然后重新安装内核条目。'
						]
					},
					{ p: '重启电脑：内核只在启动时读取这个参数。内核总共只保留四条这样的条目，所有设备合在一起算，而且第二个 `usbhid.quirks` 会覆盖第一个：如果你已经有一个，请把两者合并。不要照抄更长的列表。' },
					{ note: `第二种办法正在测试：一个由 udev 在接入调音台时启动的后台小服务，读取调音台发出的内容，然后丢弃。有了它，就不需要重启，也不需要内核参数。在它发布之前，请用内核参数。如果两种保护都没有启用，${NAME} 也会拒绝打开调音台，它的辅助程序 \`openstentor-protect\` 会在改动任何东西之前先给出方案。` },
					{ p: '如果调音台已经卡死，重启它。详情见[关于卡死保护的帮助页面](docs:install#freeze-protection)。' }
				]
			},
			{
				id: 'where',
				title: `${NAME} 能帮上什么`,
				blocks: [
					{ p: `${NAME} 实时读取调音台的状态，并在电脑上设置它：人声、推子、混音、音效垫、录音和 Show（整套设置）。它首先支持 Linux，Windows 和 macOS 版本还没有连接调音台试用过。它采用 MPL-2.0 许可证，不收费。[去下载](downloads)，或者看看[它能做什么](features)。` }
				]
			}
		],
		questions: [
			[`${COMPATIBLE} 在 Linux 上有 RØDE 官方应用吗？`, '没有。RØDECaster App 只有 Windows 和 macOS 版，RØDE 也说它的软件官方不支持 Linux。调音台本身会被识别为 USB 音频设备。'],
			['RODECaster Pro 2 能配合 PipeWire 使用吗？', '声音可以。在一台固件为 1.7.7、处于多轨加扩展模式的调音台上，PipeWire 会列出六个立体声输出和十个立体声输入。其他模式的数据我们还没有采集。'],
			['我的 RODECaster Pro 2 在 Linux 上识别不到，该查什么？', '用能传数据的线接到 USB 1 接口，运行 `lsusb -d 19f7:`，看系统到底能不能看到它，再看 `wpctl status`。更新 PipeWire 和系统的音频配置，并试试声卡的 Pro Audio 配置。USB 2 接口是另外一块声卡。逐项检查见[识别不到或没有声音](guide:detect)。'],
			['为什么我调音台的推子卡死了？', '一个与调音台控制接口通信的程序不再读取它，调音台就一直等下去。要让这个接口一直有程序在读：本页的内核参数就是这个作用。已经卡死的话，重启调音台即可恢复。'],
			['在 Linux 上能让每个推子单独录一条音轨吗？', '可以。多轨开启后，每个推子在 PipeWire 里都是单独的输入设备，所以 OBS、Ardour、Reaper 或 Audacity 可以分别录制。输入列表见 [OBS 指南](guide:obs)，里面也说明了哪些我们还没试过。'],
			['我刚接上调音台，从哪里开始？', '把它接到 USB 1 接口，打开 OpenStentor。第一次启动时，一旦有调音台应答，设置向导会自己打开，共六步，每一步都可以跳过：语言和主题、调音台及其固件、麦克风、耳机、推子的安排，以及已设置的内容。之后可以从“设置”和“关于”再次打开。不会在调音台上新建、清除或重置任何内容。这部分已经写好，还没有在真实调音台上试过。']
		]
	},

	pads: {
		slug: 'rodecaster-yinxiaodian-daoru',
		title: `给 ${COMPATIBLE} 的音效垫导入音效`,
		seoTitle: '给 RØDECaster 音效垫导入音效',
		description: '从电脑把 WAV 或 MP3 音效导入 RODECaster Pro 2 的音效垫（SMART 打击垫）：调音台接受什么格式，以及在 RØDE 应用无法运行的 Linux 上怎么做。',
		summary: '音效垫接受什么，有哪几种导入方式，以及在 Linux 上怎么做。',
		lead: `${COMPATIBLE} 的音效垫播放 WAV 或 MP3 文件。在 Windows 和 macOS 上，用 RØDE 的应用拖放就能导入。在 Linux 上得换一种办法，而这种办法是有的。调音台也可以直接把声音录进音效垫，完全不需要电脑。`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'accepts',
				title: '调音台接受什么',
				blocks: [
					{
						ul: [
							'只接受 WAV 或 MP3 文件。RØDE 的指南是这么说的，而且调音台会删掉它读不了的文件。',
							'每组八个音效垫，共八组：64 个声音，存放在 4 GB 的内部存储里。',
							'把声音放到一个音效垫上，会替换原来在那里的声音。'
						]
					},
					{ p: `调音台播放 48 kHz、24 位的立体声 WAV。其他格式的文件，${NAME} 会替你转换。想用 ffmpeg 手动转换：` },
					{ code: 'ffmpeg -i my-sound.ogg -ar 48000 -ac 2 -c:a pcm_s24le my-sound.wav' }
				]
			},
			{
				id: 'ways',
				title: '导入音效垫的几种方式',
				blocks: [
					{
						ul: [
							'**在调音台上。** 可以把任意音源直接录进音效垫，不需要电脑。见 RØDE 的 [SMART pads 指南](https://rode.com/en/user-guides/rodecaster-pro-ii/using-the-smart-pads)。',
							'**用 RØDE 的应用，** 在 Windows 或 macOS 上：把调音台接到 USB 1，再把文件拖到音效垫上。',
							`**用 ${NAME}，** 在 Linux 上：做法一样，在“音效垫”页面里操作。`
						]
					},
					{ p: '理论上，任何文件管理器都可以往调音台里拷贝，因为它在传输模式下会把音效垫的存储当作 USB 磁盘开放出来。实际上，RØDE 没有公开这块存储的结构，所以我们不建议手动拷贝。' }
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
					{ note: '调音台处于传输模式时，它自己的音频和控制都会暂停：请在不直播、不录音时操作。操作之后，包括出错、取消或应用关闭时，调音台总会被带出传输模式。万一它停在传输模式里，拔掉 USB 线再插上。' },
					{ p: `进展：这部分已经写好，在真实 ${COMPATIBLE} 上的检验正在进行。见[功能列表](features)和[测试结果](tests)。` }
				]
			}
		],
		questions: [
			['音效垫上能放哪些文件？', 'WAV 和 MP3。其他格式要先转换；应用会用 ffmpeg 帮你转。'],
			['RODECaster Pro 2 能存多少个声音？', '六十四个，每个音效垫一个：八组，每组八个音效垫。内部存储是 4 GB。'],
			['不用 RØDE 的应用也能导入音效垫吗？', '可以。直接在调音台上录进音效垫，或者用能处理调音台传输模式的应用，比如 OpenStentor 在 Linux 上的做法。'],
			['为什么导入音效垫时声音停了？', '在传输模式下，调音台会暂停音频和控制，这样才能把存储开放给电脑。传输一结束，它就恢复。'],
			['音效垫能播放电脑里的声音吗？', '可以，用 OpenStentor：触发音效垫的编辑器里有“在这台电脑上”，按下音效垫时可以播放声音、按下快捷键或运行命令。OpenStentor 必须在运行。这部分已经写好，还没有在真实调音台上试过。'],
			['怎么播放不在调音台上的声音？', '在 OpenStentor 里，“音效垫”页面有第二面，“在这台电脑上”：一块音效键，每个播放声音库里的一个声音，想放多少放多少。音效键可以通过点击、调音台的 MIDI 触发音效垫、键盘快捷键或命令行来播放，走常用输出，或走调音台的一个通道，让声音进入直播流。不会向调音台写入任何内容。这部分已经写好，还没有在真实调音台上试过。']
		]
	},

	recordings: {
		slug: 'rodecaster-luyin-daochu',
		title: `把 ${COMPATIBLE} 的录音拷到电脑`,
		seoTitle: '把 RØDECaster 的录音导到电脑',
		description: '把 RODECaster Pro 2 的录音拷到 Linux 电脑：用读卡器读 microSD 卡，用调音台的 USB 传输模式，或者用 OpenStentor 做带校验的拷贝。',
		summary: '读卡器读卡、USB 传输模式，以及逐个文件校验的拷贝。',
		lead: `${COMPATIBLE} 的录音存放在它的 microSD 卡（或 USB 存储设备）上，是 24 位、48 kHz 的 WAV 文件。你可以用读卡器读卡，可以让调音台通过 USB 开放这张卡，也可以用 ${NAME}，它还会检查每份拷贝是否完整。`,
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
							'在文件管理器里打开它，拷贝文件。Linux 内核 5.7 及以上原生支持卡上的 exFAT 格式；更旧的内核需要 `exfatprogs` 或 `exfat-fuse` 软件包。',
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
					{ p: '用调音台的 USB 1 接口连接电脑。要让电脑看到存储卡，得先让调音台进入“传输模式”（Transfer Mode）：在 Windows 和 macOS 上，这由 RØDE 的应用来完成。之后这张卡会在电脑上作为一个单独的 USB 磁盘出现，卷标是 `RodeCaster`，格式同样是 exFAT，文件夹结构和上面一样。' },
					{ p: '在此期间，调音台就像卡被取走了一样，并且会暂停音频，所以不要在直播或录制时操作。如果中途拔了线，插回去，从头再来。' }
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
							'它会让调音台进入传输模式，只认调音台的卡，不碰其他磁盘，完成后把卡交还给调音台。',
							'它从不往卡里写入，也从不从卡里删除。',
							'每个文件拷贝完后，会按大小和 SHA-256 检查。',
							'中断的拷贝会从停下的地方继续，已经拷过的录音会显示为已拷贝。',
							'它还可以播放拷好的录音，并用 ffmpeg 把音轨导出为 FLAC 或 MP3。'
						]
					},
					{ note: `进展：这部分已经写好，在真实 ${COMPATIBLE} 上的检验正在进行。如果调音台停在传输模式里，拔掉 USB 线再插上。` }
				]
			}
		],
		questions: [
			['RODECaster Pro 2 的录音存在哪里？', '存在 microSD 卡上，或者 USB-C 存储设备上，是 24 位、48 kHz 的 WAV 文件。调音台可以同时录到两处。'],
			['拷贝录音需要 RØDE 的应用吗？', '不需要。把卡取出来用读卡器读，什么都不用装。通过 USB 线拷贝的话，要有一个应用让调音台进入传输模式。'],
			['Linux 能读调音台的存储卡吗？', '能。这张卡是 exFAT 格式，Linux 内核 5.7 及以上不需要额外的软件包就能读。'],
			['调音台开着的时候取卡安全吗？', '照 RØDE 的建议，先在调音台的菜单里弹出，或者先关机，绝不要在录音期间取卡。']
		]
	},

	faders: {
		slug: 'rodecaster-yingyong-fenpei-tuizi',
		title: '让每个应用走各自的 RØDECaster 推子',
		seoTitle: '每个应用一个 RØDECaster 推子',
		description: '用 PipeWire 把 Linux 电脑上的游戏、音乐和聊天分别送到 RODECaster Pro 2 的不同推子上，单独调低其中一个，不影响其他。',
		summary: '用 PipeWire，不装任何驱动，把游戏、音乐和聊天放到不同的推子上。',
		lead: `想调低游戏声音、又不想调低朋友的声音，就得让每个应用走自己的通道。在 Windows 和 macOS 上，这由 RØDE 的驱动提供。在 Linux 上，${COMPATIBLE} 本来就把这些通道作为普通的 USB 输出提供出来，PipeWire 可以把每个应用送到其中一个。`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'setup',
				title: '设置调音台',
				blocks: [
					{ p: '在调音台的 USB 设置里打开多轨，并选择扩展 USB 1 输入。调音台随后会以 `19f7:0094` 回到 USB 总线上。我们只采集过这个模式的数据；其他模式[列在这里](guide:linux#usb-modes)。检查一下：' },
					{ code: 'lsusb -d 19f7:\nwpctl status' },
					{ p: '播放一侧应该列出六个输出：RODECaster Pro II System、Chat、Game、Music、Virtual A 和 Virtual B。在调音台上，它们各自是一个单独的通道，所以要在调音台上给每个通道分配一个推子。' }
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
					{ p: '这在 PipeWire 上通过它的 PulseAudio 兼容层工作。移动的效果持续到应用重启为止。' },
					{
						ul: [
							'**通话。** 两个方向都用 Chat 这一对：输出选 RODECaster Pro II Chat，通话应用的输入选 RODECaster Pro II Microphone。调音台会把对方从他听到的声音里去掉。我们还没有在 Linux 上试过真实的通话。',
							'**自己选定了设备的应用**（有些通话和游戏应用会这样）无法从外部移动：请在它自己的设置里换设备。',
							'**声音回环。** 不要把从调音台录下来的声音再送回调音台自己的输出：你会听到自己的声音。'
						]
					}
				]
			},
			{
				id: 'app',
				title: `用 ${NAME}`,
				blocks: [
					{ p: '“电脑”页面为调音台的每个输出显示一列，颜色与它的推子一致，每个正在运行的应用显示为一张卡片，带有名称、音量和静音。把卡片拖到另一列，或者用它的菜单。“总是在这里”（始终在此）会记住这个选择，所以应用重启后会回到同一个推子上。如果某个应用自己固定了设备，它的卡片上会说明原因，并指出要改哪项设置。' },
					{ note: `进展：这个页面已经写好。在真实 ${COMPATIBLE} 上移动真实的音频流，还有待检验；你不操作，什么都不会移动。` }
				]
			}
		],
		questions: [
			['在 Linux 上能把 Discord、游戏和 Spotify 放到不同的推子上吗？', '可以，前提是调音台处于扩展多轨模式：它的 Chat、Game 和 Music 输出是普通的 PipeWire 输出，每个应用都可以送到其中一个。'],
			['在 Linux 上需要 RØDE 的虚拟设备驱动吗？', '不需要。驱动是给 Windows 和 macOS 用的。在 Linux 上，这些通道会自己出现。'],
			['为什么应用重启后又回到了主输出？', '在 pavucontrol 里或用 pactl 做的移动不会被保存。OpenStentor 的“总是在这里”会记住它。'],
			['通话该用哪个输出？', 'Chat 这一对，既是通话应用的输出，也是它的输入。调音台会把对方从他自己的返送里去掉。'],
			['可以给通道起自己的名字吗？', '在调音台上，通道用它的来源命名。在 OpenStentor 的“通道”页面可以输入名字：通道出现的地方都会显示它，它保存在电脑上，从不写入调音台。'],
			['怎么把麦克风放到另一个推子上？', '在 OpenStentor 里，按“通道”页面顶部的“整理通道”，然后把音源拖到你想要的推子上，或者先按一个，再按它要去的位置。整理时不会写入任何内容。应用任何改动之前，如果有音源一到就会被听到，页面会先询问；如果是可能引起啸叫的麦克风，也会说明。这部分已经写好，还没有在真实调音台上试过。']
		]
	},

	detect: {
		slug: 'rodecaster-linux-shibie-budao',
		title: 'Linux 识别不到 RØDECaster 或没有声音怎么办',
		seoTitle: 'Linux 上识别不到 RØDECaster',
		description: 'RODECaster Pro 2 在 Linux 上识别不到或没有声音：用 lsusb 和 wpctl 检查什么，选哪个声卡配置和输出，以及我们没试过的情况。',
		summary: '从 USB 接口到调音台通道的五步检查，以及我们还没试过的情况。',
		lead: `这一页处理两个问题：电脑根本看不到调音台，或者看到了但没有声音进出。检查从数据线开始，一路查到调音台的混音器。内容依据的是一台固件为 1.7.7 的 ${COMPATIBLE}，以及从它导出的一份 PipeWire 节点图。每一步都会说明我们看到了什么，什么还没试过。`,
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
					{ p: '厂商 ID 始终是 `19f7`。产品 ID 取决于调音台的 USB 设置。下面是你可能看到的 ID：' },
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
					{ p: '改变 USB 设置时，调音台会先从总线上消失，再以另一个 ID 回来，所以查看之前要等一等。出现前四个 ID 中的任何一个，都说明电脑看得到调音台：数据线和接口没有问题。`19f7:0026` 说明线接在了 USB 2 接口上。按 RØDE 的说法，只有 USB 1 提供多轨和存储卡的数据传输，USB 2 则是另一块两进两出的声卡（[RØDE：USB 连接](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii)）。' },
					{ p: '如果 `lsusb` 什么都没列出，那不管声音系统怎么样，电脑就是没看到调音台：检查数据线、接口和电脑。我们没有试过有问题的数据线或集线器，所以不多说。' }
				]
			},
			{
				id: 'card',
				title: '2. 声音系统看得到这块声卡吗？',
				blocks: [
					{ code: 'wpctl status' },
					{ p: '在我们采集数据的调音台上，这块声卡叫“RODECaster Pro II”，使用驱动 `snd_usb_audio`，它的组件（components）里带有 USB 模式的 ID（`USB19f7:0094`）。' },
					{ p: '如果 `lsusb` 列出了调音台，而 `wpctl status` 没有列出声卡，我们手上没有能解释这种情况的数据，也不会乱猜。我们只试过一种环境：PipeWire 1.6.12。没有试过只用 PulseAudio 的系统、更旧的 PipeWire 或其他发行版。求助时，请附上 `lsusb -d 19f7:` 和 `wpctl status` 的输出。' }
				]
			},
			{
				id: 'profile',
				title: '3. 声卡选中了能显示各通道的配置吗？',
				blocks: [
					{ p: '我们采集数据的这块声卡提供三种配置（profile）：' },
					{
						ul: [
							'`off`：声卡存在，但不能播放也不能录音。',
							'`HiFi`，显示为“RODECaster Pro II”：PipeWire 为调音台列出 6 个输出和 11 个输入，以它的通道命名。名称来自系统 ALSA 配置里这块声卡的 UCM（use case）文件。',
							'`pro-audio`，显示为“Pro Audio”：2 个输出和 2 个输入。它们的端口我们没有记录。'
						]
					},
					{ p: '在桌面的声音设置里，或者 `pavucontrol` 的“Configuration”（配置）标签页里选择配置。在终端里，`pactl set-card-profile` 也能做到：声卡名称形如 `alsa_card.usb-R__DE_RODECaster_Pro_II_SERIAL-00`，其中 SERIAL 是你的调音台的序列号。声卡停在 `off` 时这样做行不行，我们没有试过。' },
					{ p: '如果你只看到一个立体声的“Analog”或“Digital”设备，可能是你的系统还不认识这台调音台的配置：先更新系统。我们自己没有遇到过这种情况。' }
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
					{ p: '其中 ID 是 `wpctl status` 显示在输出前面的数字。我们没有向这六个输出逐个播放过声音：上面这些名称是采集来的，它们各自的效果则没有验证。' }
				]
			},
			{
				id: 'console',
				title: '5. 调音台让声音通过了吗？',
				blocks: [
					{ p: '从电脑发出的声音，会到达调音台混音器的某个通道。按 RØDE 的说法，Pro II 默认把通道 7 分配给 USB 1，通道 8 分配给 USB 1 Chat，通道 9 分配给 USB 2。请在调音台的屏幕上检查：这个通道存在并且输入是 USB，没有静音，而且你监听的输出（耳机、监听音箱）收得到它。' },
					{ p: '一个输出可以送 Main Mix、Mix-Minus（混音减法）或 Custom 混音。USB Chat、USB 2 和 CallMe 默认开启 Mix-Minus：送回给某个来源的声音里，不含它自己的声音。这正是通话需要的效果，也是某个通道看起来没声音的一个原因。' },
					{ p: '这一部分更多取决于调音台，而不是 Linux。在任何电脑上都一样，RØDE 的指南讲的就是这些（[通道和输出](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels)）。' }
				]
			},
			{
				id: 'other',
				title: '另一个问题：调音台不响应了',
				blocks: [
					{ p: '如果调音台原本是正常的，在某个程序与它通信之后，推子和按键不再响应，那就是卡死。卡死有它自己的原因和解决办法：[调音台卡死的原因和预防](guide:linux#freeze)。' }
				]
			},
			{
				id: 'sources',
				title: '这些内容的来源',
				blocks: [
					{
						ul: [
							'USB ID：项目的协议笔记（`docs/protocol/values.md`，“Models and USB ids”）。',
							'名称、配置和通道：从一台 Pro II 导出并做了匿名处理的 PipeWire 节点图（`pw-dump`），作为项目的测试文件保存（`crates/computer/tests/fixtures/dynamic.json`）。',
							'调音台的默认设置：RØDE 的用户指南，项目在 2026 年 12 月读到的版本（[通道和输出](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels)、[USB 连接](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii)、[虚拟设备](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices)）。',
							'Linux：[RØDE 关于 Linux 的帮助文章](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers)，其中说明识别和使用都不保证。'
						]
					}
				]
			}
		],
		questions: [
			['我的 RODECaster Pro 2 在 Linux 上识别不到，从哪里查起？', '运行 `lsusb -d 19f7:`。如果它列出了调音台，说明电脑看得到它，问题在声音系统或调音台上。如果什么都没列出，先检查数据线、接口和电脑。'],
			['`lsusb` 显示 19f7:0026，为什么用起来都不对？', '那是 USB 2 接口，也就是另一块普通的声卡。多轨和调音台的数据请用 USB 1 接口。'],
			['调音台列出来了，但我听不到声音，怎么办？', '把系统的输出选为“RODECaster Pro II System”，然后在调音台上检查 USB 1 通道已经分配、没有静音，并且送到了你监听的输出。'],
			['你们试过哪些环境？', '只有一种：PipeWire 1.6.12，调音台固件 1.7.7。没有试过只用 PulseAudio 的系统、更旧的 PipeWire、其他发行版，也没有试过另外三种 USB 模式。'],
			['这和卡死是同一个问题吗？', '不是。卡死是某个程序与调音台通信之后，调音台不再响应。这里是电脑看不到调音台，或者没有声音通过。']
		]
	},

	obs: {
		slug: 'rodecaster-obs-duogui-luyin',
		title: 'OBS 分轨录制：每个推子单独一条音轨',
		seoTitle: 'OBS 分轨录制 RØDECaster 推子',
		description: '在 Linux 上用 PipeWire 和 OBS 做多轨录音，把 RODECaster Pro 2 的每个推子录成单独的音轨：调音台显示的十个输入，以及我们没试过的部分。',
		summary: '调音台在 PipeWire 里的十个立体声输入，每一对通道对应哪个，以及我们还没试过的 OBS 部分。',
		lead: `在 Windows 和 macOS 上，RØDE 的驱动会把 ${COMPATIBLE} 的每个推子作为单独的输入提供给 OBS。在 Linux 上不需要驱动：PipeWire 已经把每个推子列为一个立体声输入。本页讲有哪些输入，它们叫什么名字，各自用哪一对 USB 通道，数据都采集自一台调音台。我们还没有用 OBS 实际试过这些输入，OBS 部分也写明了这一点。`,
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
					{ p: '你要的是 `19f7:0094`：多轨开启，推子前或推子后，使用扩展输入。我们的数据就是在这个模式下采集的。推子前和推子后录下来的内容有什么区别，我们没有比较过。另外三种模式（`0037`、`0092`、`0078`）的数据我们没有采集：它们的设备名称可能不同。' },
					{ p: 'RØDE 的文档介绍了它在 Windows 和 macOS 上的驱动所提供的 16 通道多轨流：混音、四个 XLR 或 TRS 输入、蓝牙、音效垫，然后是 USB Main、USB Chat 和 USB Secondary。RØDE 的发布说明里写着，从固件 1.7.3 起，多轨跟随混音器的布局。下面 PipeWire 显示的，是我们在固件 1.7.7 上采集到的内容，它不是那种 16 通道的布局。' }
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
					{ p: '名称和通道对是采集来的。我们没有依次给每个推子送信号，来检查每一对是否真的对应同名推子的通道。这些名称来自声卡的配置。' }
				]
			},
			{
				id: 'obs',
				title: '3. 在 OBS 里：一个还没试过的方案',
				blocks: [
					{ note: '我们没有在 Linux 上用 OBS 实际试过这台调音台，不管是原生版本还是 Flatpak。上面的内容都采集自真机，下面的方案没有经过测试。' },
					{
						ol: [
							'在 OBS 里，为你想要的每个推子添加一个音频输入采集源，输入来自 PipeWire，并按名称选择输入：“RODECaster Pro II Fader 1”，依此类推。',
							'在 OBS 的音频设置里，给每个源分配它自己的音轨，并录制所有这些音轨。OBS 自己的文档讲了怎么做。',
							'把 OBS 设为 48 kHz，这是 RØDE 的技术规格表给出的调音台采样率（24 位）。',
							'每次只给一个推子送信号，录几秒钟，检查每条音轨里是否只有那个推子。'
						]
					},
					{ p: 'RØDE 自己关于 OBS 和多轨的页面，是为配合 Windows 和 macOS 驱动的 Duo 写的：[How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671)。' }
				]
			},
			{
				id: 'untried',
				title: '我们没有试过的',
				blocks: [
					{
						ul: [
							'OBS 本身，原生版本或 Flatpak，以及其他任何录音软件（Ardour、Audacity、Reaper）。',
							'另外三种 USB 模式，以及推子前和推子后的区别。',
							'依次推每个推子，给每一对通道送信号。',
							'PipeWire 1.6.12 以外的版本、只用 PulseAudio 的系统，以及任何其他发行版。'
						]
					},
					{ p: '在我们的测试里，录音没有引起过调音台卡死。会引起卡死的，是与它的控制接口通信的程序：[看如何避免](guide:linux#freeze)。如果上面的输入没有出现，先看[识别不到或没有声音](guide:detect)。' }
				]
			},
			{
				id: 'sources',
				title: '这些内容的来源',
				blocks: [
					{
						ul: [
							'名称、配置和通道对：从一台 Pro II 导出并做了匿名处理的 PipeWire 节点图（`pw-dump`），作为项目的测试文件保存（`crates/computer/tests/fixtures/dynamic.json`）。它是在 `19f7:0094` 模式下、用 PipeWire 1.6.12 导出的。',
							'USB ID 和多轨模式：项目的协议笔记（`docs/protocol/values.md`）。',
							'RØDE：[USB 连接用户指南](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii)、[固件发布说明](https://update.rode.com/notes/rcp2/)和调音台的技术规格表。'
						]
					}
				]
			}
		],
		questions: [
			['在 Linux 上能用 OBS 把 RODECaster Pro 2 的每个推子录成单独一条音轨吗？', 'PipeWire 把每个推子列为一个单独的立体声输入，所以 OBS 具备逐个采集它们所需的条件。这些输入的数据我们已在一台调音台上采集到，但还没有用 OBS 实际试过。'],
			['在 Linux 上需要 RØDE 的虚拟设备驱动吗？', '不需要。驱动是给 Windows 和 macOS 用的。在 Linux 上，这些输入是普通的 USB 通道，PipeWire 会自己列出来。'],
			['为什么我看不到十个输入？', '检查 `lsusb -d 19f7:` 是否显示 `19f7:0094`，也就是多轨开启并使用扩展输入，并检查声卡是否选中了 `HiFi` 配置：见[各项检查](guide:detect)。其他模式的数据我们没有采集。'],
			['哪个输入是完整的混音？', '“RODECaster Pro II Main”，也就是调音台的 Main 输出，在 USB 通道 1 和 2 上。']
		]
	}
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: '指南：RØDECaster Pro II 与你的电脑' };
