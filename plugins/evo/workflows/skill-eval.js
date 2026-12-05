export const meta = {
  name: 'skill-eval',
  description: 'Run eval cases for skills — one judge agent per skill, concurrency capped at 5. Defaults to changed-skills only (capability-saturation: no blanket fan-out); pass {skills:[...]} for a targeted set.',
  phases: [
    { title: 'Eval' },
    { title: 'Tally' },
  ],
}

// 派单规模纪律(arXiv 2512.08296):能力饱和——子 agent 是能力复制不是增强,
// 全量 24-skill 扇出只有协调开销。缺省 = 本轮变更集;全量 = 显式传 skills 参数。
const DEFAULT_SKILLS = [
  'plugins/evo/skills/adr',
  'plugins/evo/skills/spec',
  'plugins/evo/skills/refine',
  'plugins/evo/skills/gov',
  'plugins/dev/skills/audit',
  'plugins/dev/skills/ship',
]

const SKILLS = Array.isArray(args?.skills) && args.skills.length > 0 ? args.skills : DEFAULT_SKILLS

const VERDICT_SCHEMA = {
  type: 'object',
  properties: {
    skill: { type: 'string' },
    cases: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          id: { type: 'number' },
          verdict: { type: 'string', enum: ['pass', 'fail', 'not_judged'] },
          reason: { type: 'string' },
        },
        required: ['id', 'verdict', 'reason'],
      },
    },
    deviations: {
      type: 'array',
      items: { type: 'string' },
    },
  },
  required: ['skill', 'cases', 'deviations'],
}

const evalOne = (dir) =>
  agent(
    `读取 ${dir}/SKILL.md 与 ${dir}/evals/evals.json。对每个 eval 用例:先跑确定性断言(触发词是否出现在 SKILL description/正文的触发语列表;expected_output 提到的结构/路径/表是否在 SKILL.md 里存在——用 Grep 核实,不凭印象);机械判不了的残余才做语义裁。每用例出 verdict(pass/fail/not_judged)+ reason(引用命中或缺失的要素)。deviations 列出 SKILL 与 evals 文本脱节点(描述滞后/触发语缺/结构改名)。judge 纪律:二元判、各用例独立、判不了标 not_judged 不计入通过。`,
    { label: `eval:${dir.split('/').pop()}`, phase: 'Eval', schema: VERDICT_SCHEMA },
  ).then((v) => ({ dir, ...v }))

// 并发纪律:judge 并行上限 5(用户裁定,token 预算约束);分批串行推进
const BATCH = 5
const results = []
for (let i = 0; i < SKILLS.length; i += BATCH) {
  const batch = SKILLS.slice(i, i + BATCH)
  log(`batch ${Math.floor(i / BATCH) + 1}/${Math.ceil(SKILLS.length / BATCH)}: ${batch.length} skills`)
  const done = (await parallel(batch.map((dir) => () => evalOne(dir)))).filter(Boolean)
  results.push(...done)
}

const tally = {
  skills: results.length,
  total: 0,
  pass: 0,
  fail: 0,
  not_judged: 0,
  deviations: [],
  fails: [],
}
for (const r of results) {
  for (const c of r.cases || []) {
    tally.total++
    tally[c.verdict === 'pass' ? 'pass' : c.verdict === 'fail' ? 'fail' : 'not_judged']++
    if (c.verdict === 'fail') tally.fails.push(`${r.dir} #${c.id}: ${c.reason}`)
  }
  for (const d of r.deviations || []) tally.deviations.push(`${r.dir}: ${d}`)
}

const report = {
  tally,
  per_skill: results.map((r) => ({
    skill: r.dir,
    cases: (r.cases || []).map((c) => `${c.id}:${c.verdict}`),
  })),
}

log(`eval batch: ${tally.skills} skills, ${tally.pass}/${tally.total} pass, ${tally.not_judged} not_judged`)
report
