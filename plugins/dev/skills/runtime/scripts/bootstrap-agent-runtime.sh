#!/usr/bin/env bash
# bootstrap-agent-runtime.sh — Linux(apt)/macOS(brew)agent 运行时部署器
# 与 Windows 版 bootstrap-agent-runtime.ps1 同构;LAN 端点(lan-ubuntu/lan-linux/lan-mac)用。
# 先例:Yuiceee/quick-dev-setup(官方源可达性判定→镜像自动切换)、TDengine(幂等配置追加)。
# 中国镜像:rust=rsproxy.cn / go=goproxy.cn / npm=npmmirror / pypi=tuna / brew=中科大
# 用法:bash bootstrap-agent-runtime.sh [--runtime-root DIR](缺省 ~/.agent-runtime)
set -euo pipefail

RUNTIME_ROOT="${RUNTIME_ROOT:-$HOME/.agent-runtime}"
[ "${1:-}" = "--runtime-root" ] && RUNTIME_ROOT="$2"
OS="$(uname -s)"
ARCH="$(uname -m)"

step() { printf '\n==> %s\n' "$1"; }
have() { command -v "$1" >/dev/null 2>&1; }

# add_config_if_not_exist <行> <rc文件>(幂等追加,TDengine 判例)
add_cfg() {
    local line="$1" rc="$2"
    mkdir -p "$(dirname "$rc")"
    grep -qxF "$line" "$rc" 2>/dev/null || printf '%s\n' "$line" >> "$rc"
}

# rc 文件探测(Yuiceee 判例:按登录 shell 选)
case "$(basename "${SHELL:-/bin/bash}")" in
    zsh)  RC="$HOME/.zshrc" ;;
    bash) RC="$HOME/.bashrc" ;;
    fish) RC="$HOME/.config/fish/config.fish" ;;
    *)    RC="$HOME/.profile" ;;
esac
echo "shell rc: $RC"

# ── 0. 网络判定:官方源可达性(可达走官方,不可达自动切镜像)──
step "网络环境判定"
check_url() { curl --connect-timeout 5 -s "$1" >/dev/null 2>&1; }
MIRROR=0
if check_url https://static.rust-lang.org; then
    echo "官方源可达,走官方"
else
    MIRROR=1
    echo "官方源不可达,走中国镜像(rsproxy/goproxy/npmmirror/tuna)"
fi

# ── 1. 系统包通道:apt(Linux)/ brew(macOS)──
step "系统包通道($OS)"
if [ "$OS" = "Darwin" ]; then
    if ! have brew; then
        /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
    fi
    if [ "$MIRROR" = 1 ]; then
        # Homebrew 中科大镜像(brew 自身更新与 API 面生效)
        add_cfg 'export HOMEBREW_API_DOMAIN="https://mirrors.ustc.edu.cn/homebrew-bottles/api"' "$RC"
        add_cfg 'export HOMEBREW_BOTTLE_DOMAIN="https://mirrors.ustc.edu.cn/homebrew-bottles"' "$RC"
    fi
    PKG="brew install"
else
    if have apt; then
        sudo apt-get update -y
        PKG="sudo apt-get install -y"
    else
        echo "非 apt 发行版($(cat /etc/os-release 2>/dev/null | head -1)),人工适配包通道" >&2
        exit 1
    fi
fi

mkdir -p "$RUNTIME_ROOT"

# ── 2. 基础 CLI 批量(两通道同名包)──
step "基础 CLI 批量"
$PKG git curl wget jq ripgrep zoxide 7zip ffmpeg rclone 2>/dev/null || \
$PKG git curl wget jq ripgrep zoxide p7zip-full ffmpeg rclone 2>/dev/null || true
have gh || $PKG gh 2>/dev/null || true
have just || $PKG just 2>/dev/null || true

# ── 3. Rust(rustup;镜像时 rsproxy)──
step "Rust"
if [ "$MIRROR" = 1 ]; then
    export RUSTUP_DIST_SERVER="https://rsproxy.cn"
    export RUSTUP_UPDATE_ROOT="https://rsproxy.cn/rustup"
    add_cfg 'export RUSTUP_DIST_SERVER="https://rsproxy.cn"' "$RC"
    add_cfg 'export RUSTUP_UPDATE_ROOT="https://rsproxy.cn/rustup"' "$RC"
    curl --proto '=https' --tlsv1.2 -sSf https://rsproxy.cn/rustup-init.sh | sh -s -- -y
else
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
fi
. "$HOME/.cargo/env" 2>/dev/null || true
add_cfg '. "$HOME/.cargo/env"' "$RC"
mkdir -p ~/.cargo
if [ "$MIRROR" = 1 ]; then
    cat > ~/.cargo/config.toml <<'EOF'
[source.crates-io]
replace-with = 'rsproxy-sparse'
[source.rsproxy]
registry = "https://rsproxy.cn/crates.io-index"
[source.rsproxy-sparse]
registry = "sparse+https://rsproxy.cn/index/"
[registries.rsproxy]
index = "https://rsproxy.cn/crates.io-index"
[net]
git-fetch-with-cli = true
EOF
fi

# ── 4. Node(官方稳定版;镜像时 npmmirror)──
step "Node.js LTS"
if ! have node; then
    if [ "$OS" = "Darwin" ]; then brew install node@lts || brew install node
    else
        # 镜像道优先:njuforge Nodesource 镜像;官方道兜底(慢网判例:lan-ubuntu 编译超时)
        curl -fsSL https://deb.nodesource.com/setup_lts.x | sudo -E bash - \
            && sudo apt-get install -y nodejs \
            || { curl -fsSL https://npmmirror.com/mirrors/node/latest-v22.x/node-v22-linux-x64.tar.xz -o /tmp/node.tar.xz \
                 && sudo tar -xJf /tmp/node.tar.xz -C /usr/local --strip-components=1; }
    fi
fi
if [ "$MIRROR" = 1 ]; then
    npm config set registry https://registry.npmmirror.com
fi

# ── 5. Go(goproxy.cn)──
step "Go"
if ! have go; then
    if [ "$OS" = "Darwin" ]; then brew install go
    else
        GOVER="$(curl -fsSL 'https://go.dev/VERSION?m=text' | head -1)"
        curl -fsSL "https://mirrors.aliyun.com/golang/${GOVER}.linux-${ARCH}.tar.gz" -o /tmp/go.tgz \
            || curl -fsSL "https://go.dev/dl/${GOVER}.linux-${ARCH}.tar.gz" -o /tmp/go.tgz
        sudo rm -rf /usr/local/go && sudo tar -C /usr/local -xzf /tmp/go.tgz
        add_cfg 'export PATH="/usr/local/go/bin:$PATH"' "$RC"
    fi
fi
go env -w GOPROXY=https://goproxy.cn,direct 2>/dev/null || true

# ── 6. Python + uv(tuna 镜像)──
step "Python + uv"
$PKG python3 python3-pip python3-venv 2>/dev/null || true
if ! have uv; then
    curl -LsSf https://astral.sh/uv/install.sh | sh
    add_cfg 'export PATH="$HOME/.local/bin:$PATH"' "$RC"
    export PATH="$HOME/.local/bin:$PATH"
fi
mkdir -p ~/.config/uv
if [ "$MIRROR" = 1 ]; then
    cat > ~/.config/uv/uv.toml <<'EOF'
[[index]]
url = "https://mirrors.tuna.tsinghua.edu.cn/pypi/web/simple"
default = true
EOF
fi

# ── 7. agent-primitives 五原语 + servo-fetch(官方 install.sh 免编译,LAN 慢链判例)──
step "agent-primitives + servo-fetch"
export PATH="$HOME/.local/bin:$PATH"
uv tool install --force git+https://github.com/raystyle/agent-primitives.git 2>/dev/null \
    || echo "  agent-primitives 装失败(网络/仓库可达性),人工跟"
if ! have servo-fetch; then
    curl -fsSL https://raw.githubusercontent.com/konippi/servo-fetch/main/install.sh | sh 2>/dev/null \
        || echo "  servo-fetch 官方装道失败;备选 cargo install --git(慢链注意 5min 超时)"
fi

step "bootstrap 完成:装位 $RUNTIME_ROOT;rc=$RC;验证闭环见 runtime skill"
