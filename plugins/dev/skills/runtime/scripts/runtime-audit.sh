#!/usr/bin/env bash
# runtime-audit.sh — LAN 端点(lan-ubuntu/lan-linux/lan-mac)运行时自适应审计治理器
# 与 bootstrap-agent-runtime.sh(全量装)互补:本脚本 **探测→按机差异裁定→幂等治理→终验**。
# 先例:Yuiceee/quick-dev-setup(可达性判定)、TDengine setup_env(add_config_if_not_exist 幂等)。
# 自适应维度(实测差异):包道(apt/brew)、shell(rc 探测)、镜像(官方可达则不切)、
#   双头冲突(fnm vs 系统 node 双装→保系统删 fnm 判例)、keg-only(PATH 链)、权限(npm -g prefix)。
# 升级/版本切换(用户裁定内置):
#   node:brew upgrade node / apt Nodesource 重跑(单版本直装,fnm 已全退)
#   rust:rustup update(rustup toolchain install <v> 切换)
#   uv:uv self update;uv python install <v> 多版本,项目 pin 用 .python-version
#   五原语:uv tool upgrade agent-primitives;servo-fetch:cargo install --git 重跑
# 用法:bash runtime-audit.sh [--fix](缺省只报不修)
# 幂等:重复跑安全;已达标项跳过;rc 改动有 .bak-audit 备份。

set -uo pipefail
FIX=0
[ "${1:-}" = "--fix" ] && FIX=1

OS="$(uname -s)"
PKGM=""
command -v brew >/dev/null 2>&1 && PKGM="brew"
command -v apt >/dev/null 2>&1 && PKGM="${PKGM:-apt}"

case "$(basename "${SHELL:-/bin/bash}")" in
    zsh)  RC="$HOME/.zshrc" ;;
    bash) RC="$HOME/.bashrc" ;;
    *)    RC="$HOME/.profile" ;;
esac

PASS=0; FAIL=0; FIXED=0
ok()   { printf '  ok   %s\n' "$1"; PASS=$((PASS+1)); }
bad()  { printf '  FAIL %s\n' "$1"; FAIL=$((FAIL+1)); }
fixed(){ printf '  fix  %s\n' "$1"; FIXED=$((FIXED+1)); }

have() { command -v "$1" >/dev/null 2>&1; }

# add_cfg <行>(幂等;--fix 时才写)
add_cfg() {
    grep -qxF "$1" "$RC" 2>/dev/null && return 0
    if [ "$FIX" = 1 ]; then
        [ -f "$RC" ] && cp "$RC" "$RC.bak-audit"
        printf '%s\n' "$1" >> "$RC"
        fixed "rc 追加: $1"
    else
        bad "rc 缺: $1"
    fi
}

echo "==> 机器面: $OS / $PKGM / rc=$RC (fix=$FIX)"

# ── 1. 运行时矩阵(node/npm/pnpm/bun/go/rust/uv/python/五原语)──
echo "==> 1. 运行时矩阵"
for c in node npm pnpm bun go cargo rustc uv python3 git jq rg; do
    have "$c" && ok "$c $($c --version 2>/dev/null | head -1)" || bad "$c 缺"
done
for c in ctxs files streams ports pipes; do
    have "$c" && ok "$c" || bad "$c 缺(uv tool install git+…/agent-primitives)"
done
have servo-fetch && ok "servo-fetch" || bad "servo-fetch 缺(install.sh 或 cargo install --git)"

# ── 2. 版本头唯一性(双头检测:fnm/系统 node 并存判例)──
echo "==> 2. 版本头唯一性"
if have fnm; then
    if [ "$FIX" = 1 ]; then
        # 双头裁定:系统 node 活 → fnm 退役(删除体+rc 行)
        if have node && [ ! "$(command -v node)" = *"fnm"* ]; then
            rm -f "$(command -v fnm)"
            sed -i.bak-audit '/fnm/d; /FNM_DIR/d; /FNM_NODE_DIST_MIRROR/d' "$RC" 2>/dev/null
            fixed "fnm 退役(系统 node 在先);rc 已备份 .bak-audit"
        else
            bad "fnm 在但系统 node 不明,人工裁定"
        fi
    else
        bad "fnm 与系统 node 双头(系统 node 在则 fnm 应退)"
    fi
else
    ok "node 版本头唯一"
fi

# ── 3. 中国镜像(可达性自适应:官方可达则不钉镜像)──
echo "==> 3. 镜像源"
curl --connect-timeout 4 -s https://registry.npmjs.org >/dev/null 2>&1 || {
    npm config get registry 2>/dev/null | grep -q npmmirror && ok "npm: npmmirror" || {
        [ "$FIX" = 1 ] && npm config set registry https://registry.npmmirror.com && fixed "npm registry → npmmirror" || bad "npm registry 未切 npmmirror"
    }
}
have go && go env GOPROXY 2>/dev/null | grep -q goproxy.cn && ok "go: goproxy.cn" \
    || { [ "$FIX" = 1 ] && have go && go env -w GOPROXY=https://goproxy.cn,direct && fixed "GOPROXY → goproxy.cn" || bad "GOPROXY 未配"; }
grep -q rsproxy "$RC" 2>/dev/null && ok "rust: rsproxy(rc)" || \
    { add_cfg 'export RUSTUP_DIST_SERVER="https://rsproxy.cn"'; add_cfg 'export RUSTUP_UPDATE_ROOT="https://rsproxy.cn/rustup"'; }
if [ "$PKGM" = "brew" ]; then
    grep -q HOMEBREW_BOTTLE_DOMAIN "$RC" 2>/dev/null && ok "brew: 中国源" || {
        add_cfg 'export HOMEBREW_API_DOMAIN="https://mirrors.tuna.tsinghua.edu.cn/homebrew-bottles/api"'
        add_cfg 'export HOMEBREW_BOTTLE_DOMAIN="https://mirrors.tuna.tsinghua.edu.cn/homebrew-bottles"'
    }
fi

# ── 4. rc 面(PATH 重复/死段)──
echo "==> 4. rc 治理"
DUPS=$(grep -c "export PATH.*$HOME/.local/bin" "$RC" 2>/dev/null || echo 0)
[ "${DUPS:-0}" -gt 1 ] && {
    [ "$FIX" = 1 ] && cp "$RC" "$RC.bak-audit" && \
        sed -i "0,/^export PATH.*\.local\/bin/!{/^export PATH.*\.local\/bin/d}" "$RC" && \
        fixed "rc .local/bin 重复 ${DUPS} 行收敛" || bad "rc .local/bin 重复 ${DUPS} 行"
} || ok "rc .local/bin 单行"
DEAD=$(grep "^export PATH" "$RC" 2>/dev/null | grep -o 'export PATH="[^"]*' | sed 's/export PATH="//' | cut -d: -f1 | while read -r p; do
    p2="${p/#\$HOME/$HOME}"; p2="${p2/#\~/$HOME}"; [ -n "$p2" ] && [ ! -e "$p2" ] && echo "$p"; done | head -1)
[ -z "${DEAD:-}" ] && ok "rc PATH 死段零" || bad "rc PATH 死段: $DEAD"

# ── 5. 插件面(claude marketplace 八插件)──
echo "==> 5. 插件面"
if have claude; then
    ok "claude $(claude --version 2>/dev/null | head -1)"
    for p in share context herdr config dev evo office mcps; do
        d=~/.claude/plugins/cache/harness-plugins/$p
        [ -d "$d" ] && ok "插件 $p" || bad "插件 $p 缺(claude plugin install $p@harness-plugins)"
    done
else
    bad "claude 缺"
fi

echo ""
echo "==> 终验: PASS=$PASS FAIL=$FAIL FIXED=$FIXED"
[ "$FAIL" -eq 0 ] && echo "ALL GREEN" || { echo "有 FAIL:--fix 重跑治理"; exit 1; }
