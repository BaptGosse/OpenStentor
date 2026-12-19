import { NAME } from '#lib/brand.ts';
import { LICENCE_URL } from '#lib/config.ts';
import { HOST, mailto } from '#lib/legal/publisher.ts';
import type { Block, Write } from '#lib/legal/types.ts';
import type { LegalCopy } from '../types.ts';
import { WORDS } from './guides.ts';

const write: Write = (publisher, held, source) => {
	const named = publisher.form === 'named' ? publisher : undefined;
	const complete = Boolean(named?.address && named.telephone);
	const mail = named?.email;

	const identity: Block[] = named
		? [
				{
					facts: [
						['发布者', `${named.name}，自然人，非职业性质发布`],
						['出版负责人', named.name],
						...(named.address ? ([['地址', named.address]] as [string, string][]) : []),
						...(named.telephone ? ([['电话', named.telephone]] as [string, string][]) : []),
						['联系方式', mail ? `${mailto(mail)}，或见[联系与举报](#contact)` : `${source.issues ? '通过 GitHub：见' : '见'}[联系与举报](#contact)`]
					]
				},
				...(held && !complete
					? [{ p: '托管方知道发布者的地址和电话，这是法国法律针对非职业性质发布者的规定（2004 年 6 月 21 日法律，即 loi du 21 juin 2004，第 1-1 条 II）。' }]
					: [])
			]
		: [
				{
					p: `本站由一位自然人以非职业性质发布，并依照法国法律保持匿名（2004 年 6 月 21 日法律，即 loi du 21 juin 2004，第 1-1 条 II）。${held ? '托管方知道发布者是谁，也知道如何联系他。' : ''}`
				}
			];

	return {
		title: '法律声明',
		seoTitle: '法律声明与个人数据',
		description: `谁发布 ${NAME} 网站，谁托管它，你的数据会怎样处理，代码的许可证，文中提到的商标，以及如何联系项目。`,
		lead: '谁发布本站，谁托管本站，你的访问会留下什么。然后是许可证、商标、责任范围，以及如何联系项目。',
		home: '首页',
		onThisPage: '本页内容',
		updated: '最后更新：{date}。',
		languages: '本页以法语写成，并翻译成其他语言。如有出入，以法语文本为准。',
		sections: [
			{
				id: 'publisher',
				title: '发布者',
				blocks: [...identity, { p: `本站介绍 ${NAME}，一款免费开源的应用。本站不卖任何东西，也不放广告。` }]
			},
			{
				id: 'host',
				title: '托管方',
				blocks: [
					{ p: 'GitHub 托管网页、软件包仓库和可下载的文件。' },
					{
						facts: [
							['托管方', HOST.name],
							['地址', `${HOST.street}，美国`],
							['电话', 'GitHub 声明不提供电话支持'],
							['联系方式', `[support.github.com](${HOST.support})`]
						]
					}
				]
			},
			{
				id: 'data',
				title: '你的个人数据',
				blocks: [
					{ p: '本站不向你索取任何信息，也不追踪你：没有账号，没有表单，没有 cookie，不做访问统计。页面不会从其他服务加载任何内容。' },
					{
						p: '只有一处痕迹，来自托管方。出于服务安全的考虑，GitHub 会记录每位访问者的 IP 地址，不论你在那里有没有账号。软件包仓库在同一个地址：你的包管理器查找更新时，也会留下同样的痕迹。本站发布者看不到这些日志，只能看到汇总数字，比如某个文件被下载的次数。'
					},
					{
						facts: [
							['数据控制者', `GitHub, Inc.（美国）或 GitHub B.V.（Prins Bernhardplein 200, 1097 JB Amsterdam，荷兰），以其[隐私声明](${HOST.privacy})为准`],
							['数据', 'IP 地址，以及浏览器随之发送的技术信息'],
							['目的', '服务的安全'],
							['法律依据', 'GitHub 保护其服务的合法利益'],
							['接收方', 'GitHub 及其数据处理方'],
							['保存期限', 'GitHub 没有给出这些日志的确切保存期限'],
							['欧洲以外', '数据可能传输到美国，依据 GitHub 声明遵守的欧美数据隐私框架（Data Privacy Framework），或欧盟委员会的标准合同条款'],
							['你的权利', `查阅、更正、删除、限制处理和反对。涉及这些日志，请向持有数据的 GitHub 提出：privacy@github.com。涉及你写给项目的内容，请向发布者提出：见[联系与举报](#contact)。`]
						]
					},
					{ p: '如果答复不能让你满意，你可以向法国的数据保护机构 CNIL（国家信息与自由委员会）[投诉](https://www.cnil.fr/en/plaintes)，也可以向你所在国家的相应机构投诉。' },
					{
						p: `你写给项目的内容${mail ? `如果是通过电子邮件发送的，只在你和发布者之间流转，发布者用它来回复你和改进应用，这出于维持项目运转的合法利益。如需查阅、更正、删除这些内容，或者反对这种使用，请写信到 ${mailto(mail)}。不需要账号。` : '，发布者会用来回复你和改进应用，这出于维持项目运转的合法利益。'}${source.issues ? '你在 GitHub 上写的内容是公开的，并带有你的账号名；你可以修改自己的留言，或者要求删除某条留言。' : ''}`
					},
					{ p: '应用在你的电脑上运行，不会向发布者发送使用统计，也不发送错误报告。' },
					{ p: '只有你要求时，应用才会联系本站：按钮“检查新版本”联系一次，开关“每天检查一次”（在你打开之前一直是关闭的）在应用运行期间每天最多联系一次。一次检查就是向 openstentor.baptgosse.eu 发出的一个普通请求，取回写明最新版本的文件 `version.json`。请求只带名称 OpenStentor，别无其他：没有版本，没有系统，没有标识符。和访问本站一样，它会留下上文所述的托管方记录，也就是你的 IP 地址出现在 GitHub 的日志里。不会下载或安装任何东西。' }
				]
			},
			{
				id: 'browser',
				title: '留在你浏览器里的内容',
				blocks: [
					{ p: '本站不使用 cookie。它在你的浏览器里只保存三样东西，它们不会离开浏览器，也不能用来识别你。它们只用于完成你要求的事，因此法律不要求征得你的同意，也就没有弹出横幅。' },
					{
						ul: [
							'**你选择的语言**，在菜单里选语言时保存。它会一直保留，直到你在浏览器里清除本站数据（`site-language`，保存在本地存储中）。',
							'**你选择的主题**，在菜单里选择系统、浅色或深色时保存。保留的时间与语言相同（`site-theme`，保存在本地存储中）。',
							'**你在页面中的位置**，方便你返回时找回。它随标签页一起消失（`sveltekit` 键，保存在会话存储中）。'
						]
					}
				]
			},
			{
				id: 'reply',
				title: '答辩权',
				blocks: [
					{
						p: `如果本站点名或指向了你，你可以免费在本站答辩（法国法律中的 droit de réponse）。请在发表后三个月内提出，${named ? `写信给出版负责人，${mail ? `邮箱 ${mailto(mail)}` : '方式见[联系与举报](#contact)'}` : `写信给[托管方](${HOST.support})，由它把请求转交给发布者`}。`
					}
				]
			},
			{
				id: 'licence',
				title: '许可证、名称和标志',
				blocks: [
					{
						p: `${NAME} 和本站的代码是自由软件，采用 [Mozilla 公共许可证 2.0](${source.file('LICENSE') ?? LICENCE_URL})。你可以使用、研究、修改和分享它。如果你分发修改过的文件，它们仍然适用这份许可证。`
					},
					{
						p: `${NAME} 这个名称、标志、五十根线条的图案和口号不属于这份许可证的范围，保留所有权利。你可以按发布的原样分享应用，为某个发行版打包，也可以撰文介绍。修改后的版本要换用另一个名称和标志。${source.file('TRADEMARKS.md') ? `[允许哪些做法，详见这里](${source.file('TRADEMARKS.md')})。` : '允许哪些做法的细则，将随源代码一起发布。'}`
					}
				]
			},
			{
				id: 'rode',
				title: 'RØDE 和 RØDECaster',
				blocks: [
					{ p: WORDS.independence },
					{ p: '**调音台及其显示屏。** RØDECaster Pro II 和 RØDECaster Duo 由 RØDE 设计和制造。OpenStentor 绘制了它们，不带任何标志，好让人认出自己所控制的 RØDE 设备。所展示的显示屏并非 RØDE 的：项目自行设计了自己的界面。OpenStentor 的许可证不授予对这些设备外观的任何权利。' },
					{ p: '**与调音台通信。** 我们想在 Linux 上使用自己的调音台。我们研究了它的通信方式，唯一的目的是做出与它兼容的软件。' },
					{ p: '**项目包含什么。** OpenStentor 不包含 RØDE 应用的任何代码、图片或声音。调音台用来通信的名称和数值包含在内，因为它不认识别的。' },
					{ p: `**你在这里享有权利吗？** ${mail ? `请写信到 ${mailto(mail)}` : '请写信给项目（见[联系与举报](#contact)）'}，说明是哪个页面或哪个文件。我们会回复你，并移除应当移除的内容。` }
				]
			},
			{
				id: 'components',
				title: '使用的软件和字体',
				blocks: [
					{ p: '页面包含 three.js、Svelte、SvelteKit、devalue 和 clsx，采用 MIT 许可证，以及 Radio Canada 字体，采用 SIL Open Font License 1.1。感谢它们的作者。[查看这些许可证的全文](licences)。' }
				]
			},
			{
				id: 'limits',
				title: '担保与责任',
				blocks: [
					{ p: `${NAME} 免费提供，按现状交付，不附带任何担保，依据 Mozilla 许可证第 6 条和第 7 条。` },
					{
						p: '它控制的是别人制造的设备。它刚起步不久，有些功能尚未在真实的调音台上试过，而且调音台更新之后，原本能用的功能也可能发生变化。重要的录音之前，请先备份设置并试录一次。[功能列表](features)说明了每一项的进展，指南讲了[如何避免调音台卡死](guide:linux#freeze)。'
					},
					{ p: '本站页面可能有错误，一经发现就会更正。指向其他网站的链接，所指页面不受发布者控制。' },
					{ p: '本页任何内容均不减损法律赋予你的权利，也不免除发布者依法不得免除的责任，特别是因故意或重大过失产生的责任，以及人身损害责任。' }
				]
			},
			{
				id: 'contact',
				title: '联系与举报',
				blocks: [
					{
						ul: [
							...(mail ? [`**问题、故障或页面里的错误**：写信到 ${mailto(mail)}。不需要账号。`] : []),
							...(source.issues
								? [`**公开渠道**：[在 GitHub 上提交 issue](${source.issues})。需要有账号，而且所有人都能看到：不要在里面写密码或个人数据。`]
								: mail
									? []
									: ['**问题、故障或页面里的错误**：项目的联系地址会在网站开放前公布在这里。']),
							...(mail
								? ['**安全漏洞或私人事务**：写信到同一个地址，邮件主题里不要写漏洞的细节。']
								: source.issues
									? ['**安全漏洞或私人事务**：提交一个 issue，只说明你想私下交流，不要写任何细节。']
									: []),
							`**你认为违法，或者涉及你权利的内容**：${mail ? '写信到同一个地址' : source.issues ? '用同样的方式' : '向发布者'}举报，或者[直接向托管方举报](${HOST.abuse})。`
						]
					}
				]
			},
			{
				id: 'accessibility',
				title: '无障碍',
				blocks: [
					{
						p: `本站设计时考虑了键盘操作和读屏软件。如果你的系统要求减少动画，本站就不播放动画；所有页面都跟随系统的浅色或深色主题，或者你在菜单里选择的主题。目前还没有做过无障碍审核：如果有什么妨碍了你，${mail ? `请写信到 ${mailto(mail)}` : '请[告诉我们](#contact)'}，我们会当作软件的缺陷来处理。`
					}
				]
			}
		]
	};
};

export const LEGAL: LegalCopy = { slug: 'legal', write };
