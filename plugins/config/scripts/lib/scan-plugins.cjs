// services.sh 的插件扫描核(2026-12-02 spawn 数治理抽出):
// 原内嵌 node -e 的 JS 字符串在 bash 单引号里被反复转义打脸(split/join 的
// "\n" 字面量总被写成真换行)——独立文件零转义。语义不变:
// enabled 名单过滤 + manifest mcpServers/lspServers 键 + 插件根 .mcp.json 补充
// + cache 树按版本语义比较取最新(= ls -1v)+ marketplaces sparse 树兜底。
// argv[1] = enabled 插件短名,换行分隔。stdout = "mcp:<name>"/"lsp:<name>" 行。
const fs = require("fs");
const path = require("path");
const os = require("os");

const enabled = process.argv[1].split("\n").map(s => s.trim()).filter(Boolean);
const home = os.homedir();
const out = [];

const emit = (pf) => {
  let j;
  try { j = JSON.parse(fs.readFileSync(pf, "utf8")); } catch { return; }
  if (!j || !j.name || !enabled.includes(j.name)) return;
  for (const k of Object.keys(j.mcpServers || {})) out.push("mcp:" + k);
  for (const k of Object.keys(j.lspServers || {})) out.push("lsp:" + k);
  const root = path.dirname(path.dirname(pf));
  try {
    const m = JSON.parse(fs.readFileSync(path.join(root, ".mcp.json"), "utf8"));
    for (const k of Object.keys(m.mcpServers || {})) out.push("mcp:" + k);
  } catch { /* 插件根无 .mcp.json 常态 */ }
};

const walk = (dir) => {
  let es;
  try { es = fs.readdirSync(dir, { withFileTypes: true }); } catch { return; }
  for (const e of es) {
    if (e.name.startsWith(".")) continue;
    const fp = path.join(dir, e.name);
    if (e.isDirectory()) walk(fp);
    else if (e.name === "plugin.json") emit(fp);
  }
};
walk(path.join(home, ".claude/plugins/marketplaces"));

const cacheDir = path.join(home, ".claude/plugins/cache");
let mks;
try { mks = fs.readdirSync(cacheDir); } catch { mks = []; }
for (const mk of mks) {
  let plugins;
  try { plugins = fs.readdirSync(path.join(cacheDir, mk), { withFileTypes: true }); } catch { continue; }
  for (const p of plugins) {
    if (!p.isDirectory()) continue;
    const pdir = path.join(cacheDir, mk, p.name);
    let versions;
    try { versions = fs.readdirSync(pdir); } catch { continue; }
    const latest = versions.filter(v => /^\d/.test(v)).sort((a, b) => {
      const na = a.split(".").map(Number), nb = b.split(".").map(Number);
      for (let i = 0; i < Math.max(na.length, nb.length); i++) {
        const d = (na[i] || 0) - (nb[i] || 0);
        if (d) return d;
      }
      return 0;
    }).pop();
    if (!latest) continue;
    const pf = path.join(pdir, latest, ".claude-plugin", "plugin.json");
    if (fs.existsSync(pf)) emit(pf);
  }
}
console.log(out.join("\n"));
