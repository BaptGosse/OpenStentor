import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { TestsCopy } from '../types.ts';

export const TESTS: TestsCopy = {
	title: `${NAME} 测试与结果`,
	description: `为 ${NAME} 计划的每一项检查，以及最近一次测试在模拟调音台和真实硬件上的结果。`,
	heading: '测试',
	none: { other: '已编写 {count} 项检查，目前一项都还没有运行。' },
	overall: { other: '{count} 项检查中，{passed} 项通过，{failed} 项失败，{notRun} 项尚未运行。' },
	last: '最近一次测试在 {date}，提交 {commit}。',
	log: '完整日志',
	areas: {
		'01': '掌握调音台的每一个数值',
		'02': '永不中断的连接',
		'03': '设计系统与应用外壳',
		'04': '调音台页面',
		'05': '输入与麦克风',
		'06': '人声处理',
		'07': '音效垫与音效板',
		'08': '录音',
		'09': 'Show 与备份',
		'10': '混音、路由与监听',
		'11': '调音台设置、网络与通话',
		'12': '电脑音频集成',
		'13': '自动化与远程控制',
		'14': 'Linux 软件包',
		'15': '所有系统，所有处理器',
		'16': '应用的语言',
		'19': '网站与测试结果',
		'20': 'RØDECaster Duo',
		'21': '两台调音台同时使用'
	},
	area: '领域',
	table: '按领域和类型统计的检查',
	kinds: { static: '静态', unit: '单元', e2e: '端到端', hardware: '硬件' },
	states: { passed: '通过', failed: '失败', 'not-run': '尚未运行' },
	count: { passed: '{count} 项通过', failed: '{count} 项失败', 'not-run': '{count} 项尚未运行' },
	key: '图例',
	noCheck: '没有检查',
	total: '合计',
	ofTotal: '{passed} / {total}',
	book: '测试手册',
	byKind: '所有领域',
	campaigns: {
		title: '自动测试',
		date: '日期',
		commit: '提交',
		passed: '通过',
		failed: '失败',
		notRun: '未运行',
		share: '占比',
		empty: '第一次测试将在这里列出，附带数字和日志链接。'
	},
	hardware: {
		title: `在真实 ${COMPATIBLE} 上的测试`,
		text: '每次测试由一个人在真实调音台上按测试手册的步骤操作，并记录每一步的结果。',
		date: '日期',
		console: '调音台',
		firmware: '固件',
		passed: '通过',
		failed: '失败',
		skipped: '跳过',
		empty: '还没有在真实调音台上的测试记录。'
	},
	coverage: {
		title: '覆盖率',
		crate: 'Crate',
		lines: '测试运行到的代码行',
		of: '{percent}%，共 {total} 行',
		empty: '用单元测试测量，所以目前还没有数字。'
	}
};
