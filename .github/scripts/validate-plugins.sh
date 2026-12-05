#!/usr/bin/env bash
# 插件面校验(对齐 anthropics/claude-plugins-official 的 validate-plugin-folders):
#   1. claude plugin validate 逐目录(manifest 结构/hook/LSP/SKILL 引用)
#   2. marketplace.json ↔ plugin.json 版本同步 + $schema + LICENSE
#   3. SKILL.md frontmatter:name/description 存在且非空
#   4. .mcp.json 可解析
# 本机调试:bash .github/scripts/validate-plugins.sh
set -euo pipefail
cd "$(dirname "$0")/../.."

fail=0
note() { printf '%s\n' "$*"; }
bad()  { printf '::error::%s\n' "$*"; fail=1; }

# ── 1. claude plugin validate 逐目录 ──
have_claude=0
command -v claude >/dev/null 2>&1 && have_claude=1
for d in plugins/*/; do
  name=$(basename "$d")
  if [ "$have_claude" = 1 ]; then
    if out=$(claude plugin validate "$d" 2>&1); then
      note "ok  $name (claude plugin validate)"
    else
      bad "$name: claude plugin validate 失败"
      printf '%s\n' "$out" | sed 's/^/    /'
    fi
  else
    note "skip $name (claude 不在 PATH)"
  fi
done

# ── 2. marketplace ↔ plugin.json 同步 + license/schema ──
python - <<'EOF' || fail=1
import json, io, os, sys

fail = []
m = json.load(io.open('.claude-plugin/marketplace.json', encoding='utf-8'))
listed = {p['name']: p for p in m['plugins']}
for name, p in listed.items():
    mp = f'plugins/{name}/.claude-plugin/plugin.json'
    if not os.path.isfile(mp):
        fail.append(f'{name}: marketplace 列出但 {mp} 不存在')
        continue
    d = json.load(io.open(mp, encoding='utf-8'))
    # 版本单源:marketplace 条目不带 version(官方形),plugin.json 是唯一版本源
    if p.get('version') is not None:
        fail.append(f"{name}: marketplace 条目不应带 version(版本单源 plugin.json,官方形)")
    if d.get('description') != p.get('description'):
        fail.append(f'{name}: marketplace description 与 plugin.json 不一致')
    if d.get('license') != 'MIT':
        fail.append(f'{name}: license 非 MIT(仓 LICENSE 是 MIT)')
    if not str(d.get('$schema', '')).startswith('https://raw.githubusercontent.com/anthropics/claude-code/main/schemas/'):
        fail.append(f'{name}: plugin.json 缺官方 $schema')
    src = p.get('source')
    if src != f'./plugins/{name}':
        fail.append(f"{name}: marketplace source={src} 与目录形 ./plugins/{name} 不符")

if not os.path.isfile('LICENSE'):
    fail.append('缺 LICENSE 文件')

# SKILL frontmatter:name/description 非空
import re
n = 0
for p in __import__('glob').glob('plugins/*/skills/*/SKILL.md'):
    n += 1
    body = io.open(p, encoding='utf-8').read()
    m2 = re.match(r'^---\n(.*?)\n---\n', body, re.S)
    if not m2:
        fail.append(f'{p}: 无 frontmatter'); continue
    fm = m2.group(1)
    nm = re.search(r'^name:\s*(\S.*)$', fm, re.M)
    ds = re.search(r'^description:\s*>-?\s*$|^description:\s*(\S.*)$', fm, re.M)
    if not nm:
        fail.append(f'{p}: 缺 name')
    if not ds:
        fail.append(f'{p}: 缺 description')

# .mcp.json 可解析
for p in __import__('glob').glob('plugins/*/.mcp.json'):
    try:
        json.load(io.open(p, encoding='utf-8'))
    except Exception as e:
        fail.append(f'{p}: JSON 解析失败 {e}')

print(f'check2: marketplace/license/schema/frontmatter({n} skills)/mcp.json — '
      + ('ALL OK' if not fail else f'{len(fail)} FAIL'))
for f in fail:
    print('  FAIL', f)
sys.exit(1 if fail else 0)
EOF

if [ "$fail" = 0 ]; then
  note "validate-plugins: 全部通过"
else
  bad "validate-plugins: 有失败项"
fi
exit "$fail"
