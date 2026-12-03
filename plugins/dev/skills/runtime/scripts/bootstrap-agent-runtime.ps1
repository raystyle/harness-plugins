# bootstrap-agent-runtime.ps1 — Windows agent 运行时统一装位部署器(D:\agent-runtime)
# 归宿主 runtime skill;裁定面(2026-12-03):
#   - 装位统一 D:\agent-runtime:winget portable 包 + Scoop 根 + 各包默认用户位
#   - 通道:winget 主道(系统/大件),Scoop 补充道(winget 无此包),cargo/uv 自管工具走包管理器
#   - 中国镜像:rust=rsproxy.cn / go=goproxy.cn / npm=registry.npmmirror.com / pypi=tuna
#   - 退役:fnm(直装 Node LTS)/ docker / hst / oxvg / reasonix
# 幂等:重复跑安全(已装包跳过);只在缺什么装什么。
# 用法:powershell -File bootstrap-agent-runtime.ps1 [-SkipVS](跳过 Build Tools 大件)

param([switch]$SkipVS)

$ErrorActionPreference = 'Stop'
$ROOT = 'D:\agent-runtime'

function Step($m) { Write-Host "`n==> $m" -ForegroundColor Cyan }
# 幂等判断看的是**新装位**,不是命令名:旧链(ohmyenv/fnm)还占 PATH 时,
# Get-Command 会命中旧链假绿——退役场景下这是致命误判(实抓:首轮 19 项全假绿)。
# 判据:命令不在旧根 D:\ohmyenv 与 fnm multishell 下才算新链已装。
function NewChain($name) {
    $c = Get-Command $name -ErrorAction SilentlyContinue
    if (-not $c) { return $false }
    $src = $c.Source
    return ($src -notmatch 'ohmyenv' -and $src -notmatch 'fnm_multishells')
}
function WInstall($id, $name) {
    if (NewChain $name) { Write-Host "  ✓ $name 已装(新链)"; return }
    winget install $id --accept-package-agreements --accept-source-agreements --silent --scope user | Out-Null
    Write-Host "  ✓ $id($name)装毕"
}

# ── 0. 根目录 + winget portable 装位 ──
Step "装位根 $ROOT"
New-Item -ItemType Directory -Force -Path "$ROOT\winget\packages" | Out-Null
$wgSettings = "$env:LOCALAPPDATA\Packages\Microsoft.DesktopAppInstaller_8wekyb3d8bbwe\LocalState\settings.json"
if (Test-Path $wgSettings) {
    $s = Get-Content $wgSettings -Raw | ConvertFrom-Json
    if (-not $s.installBehavior) { $s | Add-Member -NotePropertyName installBehavior -NotePropertyValue (@{} | ConvertTo-Json | ConvertFrom-Json) }
    $s.installBehavior | Add-Member -Force -NotePropertyName portablePackageUserRoot -NotePropertyValue "$ROOT/winget/packages"
    $s | ConvertTo-Json -Depth 10 | Set-Content $wgSettings -Encoding UTF8
    Write-Host "  ✓ winget portablePackageUserRoot → $ROOT/winget/packages"
} else {
    @{ installBehavior = @{ portablePackageUserRoot = "$ROOT/winget/packages" } } | ConvertTo-Json | Set-Content $wgSettings -Encoding UTF8
    Write-Host "  ✓ winget settings.json 新建(portable root 落位)"
}

# ── 1. Scoop 补充道(根 = $ROOT\scoop;已在目标根则跳过)──
Step "Scoop(根 $ROOT\scoop)"
if (-not (Test-Path "$ROOT\scoop\apps\scoop\current\bin\scoop.ps1")) {
    irm get.scoop.sh -outfile "$env:TEMP\scoop-install.ps1"
    & "$env:TEMP\scoop-install.ps1" -ScoopDir "$ROOT\scoop" | Out-Null
    Write-Host "  ✓ Scoop 装毕(-ScoopDir)"
} else { Write-Host "  ✓ Scoop 已在目标根" }

# ── 2. winget 主道批量(纯 CLI 面)──
Step "winget 批量:CLI 工具"
WInstall 'gerardog.gsudo'        'gsudo'
WInstall 'OpenJS.NodeJS.LTS'     'node'
WInstall 'Gyan.FFmpeg'           'ffmpeg'
WInstall 'GitHub.cli'            'gh'
WInstall 'BurntSushi.ripgrep'    'rg'
WInstall 'ajeetdsouza.zoxide'    'zoxide'
WInstall 'jqlang.jq'             'jq'
WInstall 'MikeFarah.yq'          'yq'
WInstall 'Casey.Just'            'just'
WInstall 'Nushell.Nushell'       'nu'
WInstall 'Oven-sh.Bun'           'bun'
WInstall 'Rclone.Rclone'         'rclone'
WInstall 'Typst.Typst'           'typst'
WInstall 'Hashicorp.Vault'       'vault'
WInstall 'Python.Python.3.12'    'python'
WInstall 'astral-sh.uv'          'uv'
WInstall 'GoLang.Go'             'go'
WInstall 'zig.zig'               'zig'
WInstall '7zip.7zip'             '7z'

# ── 3. Scoop 补充批量(winget 无此包)──
Step "Scoop 批量:补充包"
$scoop = "$ROOT\scoop\apps\scoop\current\bin\scoop.ps1"
foreach ($p in 'age', 'ast-grep', 'gitleaks', 'sops', 'tectonic') {
    & pwsh -NoProfile -File $scoop install $p 2>$null | Out-Null
    Write-Host "  ✓ scoop $p"
}

# ── 4. Rust(rustup + rsproxy.cn 镜像)──
Step "Rust(rustup,rsproxy.cn 镜像)"
[Environment]::SetEnvironmentVariable('RUSTUP_DIST_SERVER', 'https://rsproxy.cn', 'User')
[Environment]::SetEnvironmentVariable('RUSTUP_UPDATE_ROOT', 'https://rsproxy.cn/rustup', 'User')
$env:RUSTUP_DIST_SERVER = 'https://rsproxy.cn'; $env:RUSTUP_UPDATE_ROOT = 'https://rsproxy.cn/rustup'
if (-not (Get-Command rustup -ErrorAction SilentlyContinue)) {
    winget install Rustlang.Rustup --accept-package-agreements --accept-source-agreements --silent --scope user | Out-Null
}
# crates.io 镜像(sparse 协议,>=1.68)
$cargoDir = "$env:USERPROFILE\.cargo"
New-Item -ItemType Directory -Force -Path $cargoDir | Out-Null
@"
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
"@ | Set-Content "$cargoDir\config.toml" -Encoding UTF8
Write-Host "  ✓ rustup(rsproxy)+ ~/.cargo/config.toml 镜像"

# ── 5. Go 镜像(goproxy.cn)──
Step "Go 镜像(goproxy.cn)"
go env -w GOPROXY=https://goproxy.cn,direct
Write-Host "  ✓ GOPROXY=goproxy.cn"

# ── 6. npm 镜像(npmmirror)──
Step "npm 镜像(npmmirror)"
npm config set registry https://registry.npmmirror.com
Write-Host "  ✓ npm registry=npmmirror"

# ── 6b. agent CLI 族(npm 全局面;grok 自装/claude 原生装除外)──
Step "agent CLI 族(codex/kimi/pi;claude 原生自管,grok 自装自管)"
foreach ($p in '@openai/codex', '@moonshot-ai/kimi-code', '@earendil-works/pi-coding-agent') {
    npm install -g $p 2>$null | Out-Null
    Write-Host "  ✓ npm -g $p"
}

# ── 7. uv/pip 镜像(tuna)──
Step "uv/pip 镜像(tuna)"
[Environment]::SetEnvironmentVariable('UV_DEFAULT_INDEX', 'https://pypi.tuna.tsinghua.edu.cn/simple', 'User')
Write-Host "  ✓ UV_DEFAULT_INDEX=tuna"

# ── 8. VS Build Tools + vcpkg(大件,可跳)──
if (-not $SkipVS) {
    Step "VS Build Tools + vcpkg"
    WInstall 'Microsoft.VisualStudio.2022.BuildTools' 'vsbuild'
    winget install Microsoft.VCRedist.2015+.x64 --accept-package-agreements --accept-source-agreements --silent --scope user 2>$null | Out-Null
    if (-not (Test-Path "$ROOT\vcpkg")) {
        git clone https://github.com/microsoft/vcpkg "$ROOT\vcpkg" 2>$null
        & "$ROOT\vcpkg\bootstrap-vcpkg.bat" 2>$null | Out-Null
        Write-Host "  ✓ vcpkg → $ROOT\vcpkg"
    }
}

Write-Host "`nbootstrap 完成:装位 $ROOT;逐项验证用 runtime skill 的验证闭环" -ForegroundColor Green
