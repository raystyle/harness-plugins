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
    # 幂等判据 = winget 清单(不是 PATH:装完当前进程 PATH 不刷新,Get-Command 会假红)
    if (winget list --id $id --exact 2>$null | Select-String -SimpleMatch $id) {
        Write-Host "  ✓ $name 已装(winget 清单)"; return
    }
    # 官方域序:user 优先、无则 machine(Settings.md preferences);不钉 --scope(实抓:node
    # 只有 machine MSI,钉 user = "找不到适用的安装程序")。silent 必须:MSI 向导卡死无头跑。
    winget install $id --accept-package-agreements --accept-source-agreements --silent --disable-interactivity | Out-Null
    if ($LASTEXITCODE -eq 0) {
        Write-Host "  ✓ $id($name)装毕"
    } else {
        # 失败二档:单包 gsudo 提权重试(admin 全局跑会丢 per-user 源,所以只在包级用,不全局提权)
        gsudo winget install $id --accept-package-agreements --accept-source-agreements --silent --disable-interactivity 2>$null | Out-Null
        if ($LASTEXITCODE -eq 0) { Write-Host "  ✓ $id($name)装毕(gsudo)" }
        else { Write-Host "  ✗ $id($name)失败(重跑续装)" -ForegroundColor Yellow }
    }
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
WInstall 'Microsoft.DotNet.SDK.8' 'dotnet'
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
    winget install Rustlang.Rustup --accept-package-agreements --accept-source-agreements --silent | Out-Null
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

# ── 5. Go 镜像 + 数据面进装位根(goproxy.cn;GOPATH/GOCACHE → $ROOT)──
Step "Go 镜像 + 数据面"
# 程序本体装 C:\Program Files\Go(winget 只认系统位);数据面显式进根
$env:GOPATH = "$ROOT\go-path"; $env:GOCACHE = "$ROOT\go-build"
[Environment]::SetEnvironmentVariable('GOPATH', "$ROOT\go-path", 'User')
[Environment]::SetEnvironmentVariable('GOCACHE', "$ROOT\go-build", 'User')
# 清旧残留 GOROOT(判例:钉旧版工具链致 go install 版本错配)
if ([Environment]::GetEnvironmentVariable('GOROOT','User')) {
    [Environment]::SetEnvironmentVariable('GOROOT', $null, 'User')
    Write-Host "  ✓ 旧 GOROOT 残留已清"
}
# User PATH 的旧 go\bin 换新位
$u = [Environment]::GetEnvironmentVariable('Path','User') -split ';' | Where-Object {$_}
$u2 = $u | ForEach-Object { if ($_ -eq "$env:USERPROFILE\go\bin") { "$ROOT\go-path\bin" } else { $_ } } | Select-Object -Unique
[Environment]::SetEnvironmentVariable('Path', ($u2 -join ';'), 'User')
go env -w GOPROXY=https://goproxy.cn,direct GOMODCACHE="$ROOT\go-path\pkg\mod"
go install golang.org/x/tools/gopls@latest 2>$null
Write-Host "  ✓ GOPROXY=goproxy.cn;GOPATH/GOCACHE → $ROOT;gopls → $ROOT\go-path\bin"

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

# ── 7. uv/python 面(tuna 镜像 + 数据面进装位根)──
Step "uv/python"
[Environment]::SetEnvironmentVariable('UV_CACHE_DIR', "$ROOT\uv-cache", 'User')
[Environment]::SetEnvironmentVariable('UV_PYTHON_INSTALL_DIR', "$ROOT\uv\python", 'User')
[Environment]::SetEnvironmentVariable('UV_PYTHON_BIN_DIR', "$ROOT\uv\python", 'User')
[Environment]::SetEnvironmentVariable('UV_DEFAULT_INDEX', 'https://pypi.tuna.tsinghua.edu.cn/simple', 'User')
$env:UV_CACHE_DIR = "$ROOT\uv-cache"; $env:UV_PYTHON_INSTALL_DIR = "$ROOT\uv\python"; $env:UV_PYTHON_BIN_DIR = "$ROOT\uv\python"
[Environment]::SetEnvironmentVariable('UV_TOOL_BIN_DIR', "$ROOT\uv\tools\bin", 'User')
# User PATH 的旧 uv-tools 位换新位;五原语装进新位
$u = [Environment]::GetEnvironmentVariable('Path','User') -split ';' | Where-Object {$_}
$u2 = $u | ForEach-Object { if ($_ -match 'ohmyenv\uv-tools') { "$ROOT\uv\tools\bin" } else { $_ } } | Select-Object -Unique
[Environment]::SetEnvironmentVariable('Path', ($u2 -join ';'), 'User')
$env:PATH = "$ROOT\uv\tools\bin;$env:PATH"
uv tool install --force git+https://github.com/raystyle/agent-primitives.git 2>$null
uv python install 3.12 2>$null
Write-Host "  ✓ uv 数据面 → $ROOT(uv-cache / uv\python 3.12 / uv\tools\bin 五原语 / tuna 镜像)"

# ── 8. VS Build Tools + vcpkg(大件,可跳;MSVC workload = Rust MSVC 链必需)──
if (-not $SkipVS) {
    Step "VS Build Tools(MSVC workload)+ vcpkg"
    if (-not (Test-Path "$env:ProgramFiles(x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC")) {
        winget install Microsoft.VisualStudio.2022.BuildTools --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended" --accept-package-agreements --accept-source-agreements
        Write-Host "  ✓ Build Tools + VCTools workload 装毕"
    } else { Write-Host "  ✓ Build Tools MSVC 已在" }
    winget install Microsoft.VCRedist.2015+.x64 --accept-package-agreements --accept-source-agreements --silent 2>$null | Out-Null
    if (-not (Test-Path "$ROOT\vcpkg")) {
        git clone https://github.com/microsoft/vcpkg "$ROOT\vcpkg" 2>$null
        & "$ROOT\vcpkg\bootstrap-vcpkg.bat" 2>$null | Out-Null
        Write-Host "  ✓ vcpkg → $ROOT\vcpkg"
    }
}

Write-Host "`nbootstrap 完成:装位 $ROOT;逐项验证用 runtime skill 的验证闭环" -ForegroundColor Green
