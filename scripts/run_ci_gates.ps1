# Runs the 9 CI gates locally, with CI semantics.
#
# 2026-12-25 第 37 轮补入第 9 道（version）: 校验 workspace 版本与成员间 path 依赖的
# `version` 字面量**同步** —— 该字面量是 **caret 需求**（`^x.y.z`）⇒ 不一致会
# **静默通过** cargo 解析 ⇒ 只能靠机械校验兜住（scripts/check_version_sync.ps1）。
#
# 来源: 会话 mvs_ee916c19（对抗式审核功能完善度检查）在 2026-12-19 的取证书据脚本，
# 原件在 E:\DevCache\rigin-gates.ps1；该会话因 compaction_failed 中断后，脚本未入库，
# 由合并 dev 时收进仓内（scripts/）。相对原件的改动：仓库根、target 目录、门禁清单
# 全部参数化，不再硬编码绝对路径。
#
# 用法:
#   pwsh -File scripts/run_ci_gates.ps1
#   pwsh -File scripts/run_ci_gates.ps1 -RepoRoot D:\rigin-wt\dev -TargetDir E:\DevCache\cargo\target-rigin-gates
#
# 2026-12-23 第 29 轮（0.3.0 发布）补入：`-LogDir` 参数（每道门禁的**完整**输出
# 落盘为 `<目录>/gate-<n>-<name>.log`，便于事后取证），并把子进程输出捕获由
# `$out = & $Cargo ... 2>&1` 改为**重定向到文件** —— 前者会让 cargo 死锁
# （实测：进程 2 线程、CPU 冻结、无 rustc 子进程，且各锁文件均未被占用）。
#
# 门禁与 .github/workflows/ci.yml 对齐:
#   1 fmt      -> cargo fmt --all -- --check                    （CI job: lint）
#   2 clippy   -> cargo clippy --all-targets --all-features -- -D warnings （CI job: lint）
#   3 test     -> cargo test --all-features --no-fail-fast       （CI job: test）
#   4 doc      -> cargo test --doc                              （CI job: test 的第 2 步）
#   5 release  -> cargo build --release --workspace             （CI job: build）
#   6 doc-build-> cargo doc --no-deps --workspace               （CI job: docs）
#   7 topology -> cargo test -p uai-core --lib topology         （CI job: test 的第 3 步）
#   8 evidence -> cargo test -p uai-core --lib evidence::       （CI job: test 的第 3 步）
#   9 version  -> pwsh -File scripts/check_version_sync.ps1     （CI job: lint 的第 4 步）
#
# 第 7、8 道是 2026-12-25 第 36 轮补入的: `UAI-POC-EXIT-007` 的「验证方式」=
# **CI 测试报告** —— 该准则要求「Geometry / Topology 模块可**独立于 Decomposition**
# 单独运行单元测试」⇒ 若 CI 只跑全量 `cargo test --all-features`，报告里
# **看不出**这两个模块被单独跑过 ⇒ 门禁形同虚设。
# 过滤器用**模块名**（libtest 对测试全路径做大小写敏感的子串匹配）:
#   `topology`  ⇒ `topology::tests::*`（拓扑图 ＋ 几何特征）＋ `topology_features::tests::*`
#   `evidence::` ⇒ `evidence::tests::*`（Geometry 证据聚合）
# 刻意**不**跑 `mesh::` —— mesh 解析属 MOD-001 Ingestion，不在 EXIT-007 的范围内。
#
# 第 6 道是 2026-12-20 第 25 轮补入的: 此前脚本只跑 `cargo test --doc`,
# **不覆盖** CI `docs` job 的 `cargo doc --no-deps --workspace` ——
# 而 ci.yml 的注释却写「本 job 的通过性由 scripts/run_ci_gates.ps1 的第 4 道门禁复核」,
# 事实不符。该缺口直接掩盖了一个既有缺陷（`uai-core/src/api.rs` 的公开结构体
# 文档链接到私有项 `RUNS_FILE` ⇒ rustdoc::private-intra-doc-links 报错 ⇒
# CI docs job 失败）。补入后本地门禁才真正与 CI 的 6 个 job 对齐。
#
# 本机约束（见 AGENTS.md §2）: cargo 不在 PATH 上, 需用 rustup toolchain 的绝对路径;
# 全局 CARGO_TARGET_DIR 指向共享目录, 多 agent 并行时必须覆盖为 lane 私有目录;
# 全部编译类命令必须带 `-j 1` —— 本机 31.8GB 内存, 实测空闲余量多次低于 6GB,
# 默认并行度下 rustc 会以 0xc0000409 STATUS_STACK_BUFFER_OVERRUN 崩掉
# (连 unicode-ident 这种平凡 crate 都会挂, 报错完全不指向真正原因)。

param(
    # 仓库根（默认取本脚本所在目录的上一级）
    [string]$RepoRoot = (Split-Path -Parent $PSScriptRoot),
    # 私有 target 目录（避免与他人 lane 抢同一把锁）
    [string]$TargetDir = 'E:\DevCache\cargo\target-rigin-gates',
    # cargo 可执行文件（默认取 PATH 上的 rustup proxy —— 它按仓库根
    # rust-toolchain.toml 解析 toolchain，与 CI 的 1.98.0 一致；
    # 直接调 toolchain 目录里的 cargo.exe 会绕过该 pin）
    [string]$Cargo = '',
    # 只跑指定门禁（默认全部 9 道）
    [string[]]$Only = @(),
    # 门禁输出日志目录（可选；给出则每道门禁的**完整**输出写入
    # `<目录>/gate-<n>-<name>.log`，便于事后取证；不给则用系统临时目录）
    [string]$LogDir = ''
)

$ErrorActionPreference = 'Continue'

if ([string]::IsNullOrWhiteSpace($Cargo)) {
    $cmd = Get-Command cargo -ErrorAction SilentlyContinue
    if ($cmd) {
        $Cargo = $cmd.Source
    }
    else {
        # ⚠️ 2026-12-23 第 30 轮修正：原先的 fallback 指向
        # `C:\Users\leo19\.rustup\toolchains\stable-...\bin\cargo.exe` ——
        # ① **绕过 `rust-toolchain.toml` 的 1.98 pin**（直接调 toolchain 目录里的
        #    cargo.exe 用的是 stable）⇒ MSRV 门禁形同虚设；
        # ② 路径**硬编码到单机**的 `C:\Users\leo19\.rustup`（本机真正的
        #    RUSTUP_HOME 是 `E:\DevCache\rustup`）。
        # 改为优先用 **rustup proxy**（`<CARGO_HOME>/bin/cargo.exe`）——
        # proxy 按 `rust-toolchain.toml` 解析版本（本机实测 = cargo 1.98.0）。
        $proxy = Join-Path $env:CARGO_HOME 'bin\cargo.exe'
        if (-not [string]::IsNullOrWhiteSpace($env:CARGO_HOME) -and (Test-Path $proxy)) {
            $Cargo = $proxy
        }
    }
}

if ([string]::IsNullOrWhiteSpace($Cargo)) {
    Write-Host 'cargo 未找到：PATH 上无 cargo，且 $CARGO_HOME\bin\cargo.exe 不存在。' -ForegroundColor Red
    Write-Host '请显式传入 -Cargo <rustup proxy 的绝对路径>（proxy 按 rust-toolchain.toml 解析 1.98）。' -ForegroundColor Yellow
    exit 2
}

if (-not (Test-Path $Cargo)) {
    Write-Host "cargo 未找到: $Cargo" -ForegroundColor Red
    Write-Host '可用工具链:' -ForegroundColor Yellow
    $toolchainRoot = if ([string]::IsNullOrWhiteSpace($env:RUSTUP_HOME)) {
        Join-Path $env:USERPROFILE '.rustup\toolchains'
    }
    else {
        Join-Path $env:RUSTUP_HOME 'toolchains'
    }
    Get-ChildItem $toolchainRoot -ErrorAction SilentlyContinue |
        ForEach-Object { Write-Host "  $($_.Name)" }
    exit 2
}

$env:CARGO_TARGET_DIR = $TargetDir
$env:RUSTFLAGS = '-D warnings'
$env:RUST_BACKTRACE = '1'
# 第 6 道门禁（cargo doc）必须带 RUSTDOCFLAGS="-D warnings"，
# 否则 rustdoc 的 intra-doc link 断链只报 warning、不阻断 —— 与 CI docs job 不等价。
$env:RUSTDOCFLAGS = '-D warnings'

# 门禁输出日志目录（见 `$LogDir` 参数说明）
if ([string]::IsNullOrWhiteSpace($LogDir)) {
    $gateLogDir = Join-Path ([System.IO.Path]::GetTempPath()) 'rigin-gates'
}
else {
    $gateLogDir = $LogDir
}
New-Item -ItemType Directory -Force -Path $gateLogDir | Out-Null

# 仓库根**绝对化**（2026-12-25 第 37 轮）: 与 run_st_acceptance.ps1 /
# run_st_uc_scenarios.ps1 / run_exit_criteria.ps1 同口径 —— 脚本侧必须拿到
# 绝对路径, 否则第 9 道门禁把 `-RepoRoot` 透传给子进程时, 相对路径会随
# 子进程的 CWD 解释成别的目录。
$RepoRoot = (Resolve-Path -LiteralPath $RepoRoot).Path

Push-Location $RepoRoot
try {
    $head = (& git rev-parse HEAD).Trim()
    $dirty = (& git status --porcelain | Measure-Object).Count
    Write-Host "REPO=$RepoRoot"
    Write-Host "HEAD=$head  dirty_entries=$dirty"
    Write-Host "CARGO=$Cargo  TARGET_DIR=$TargetDir  RUSTFLAGS=$env:RUSTFLAGS"
    # ⚠️ 不要裸调 `rustc --version` —— rustc 常常不在 PATH 上（见 AGENTS.md §2），
    # 裸调会抛 CommandNotFoundException（`$ErrorActionPreference = 'Continue'` 下
    # 只是打印噪声，但会掩盖「用的是哪个 toolchain」这个关键信息）。
    # 改为：先找 PATH 上的 rustc，再退回 `<CARGO_HOME>/bin/rustc.exe`（rustup proxy）。
    $rustcCmd = Get-Command rustc -ErrorAction SilentlyContinue
    if ($rustcCmd) {
        Write-Host ("rustc: " + (& $rustcCmd.Source --version))
    }
    else {
        $rustcProxy = Join-Path $env:CARGO_HOME 'bin\rustc.exe'
        if (Test-Path $rustcProxy) {
            Write-Host ("rustc: " + (& $rustcProxy --version) + '  (rustup proxy)')
        }
        else {
            Write-Host 'rustc: 未找到（PATH 与 $CARGO_HOME\bin 均无）—— 本次门禁的 toolchain 未能自证'
        }
    }

    # 第 9 道门禁**不是** cargo 命令 ⇒ 需 `Exe` 字段覆盖可执行文件
    # （前 8 道缺省用 `$Cargo`）。用**独立的 pwsh 子进程**执行, 与 CI 的
    # `pwsh -File scripts/check_version_sync.ps1` 形态一致 ⇒ 退出码可直传。
    $pwshExe = $null
    $pwshCmd = Get-Command pwsh -ErrorAction SilentlyContinue
    if ($pwshCmd) {
        $pwshExe = $pwshCmd.Source
    }
    elseif (Test-Path (Join-Path $PSHOME 'pwsh.exe')) {
        $pwshExe = Join-Path $PSHOME 'pwsh.exe'
    }
    if (-not $pwshExe) {
        Write-Host 'pwsh 未找到: 无法执行第 9 道门禁（版本同步校验）。' -ForegroundColor Red
        Write-Host '请安装 PowerShell 7+（pwsh）, 或手动运行 scripts/check_version_sync.ps1。' -ForegroundColor Yellow
        exit 2
    }
    $versionSyncScript = Join-Path $RepoRoot 'scripts/check_version_sync.ps1'

    $gates = @(
        @{ Name = '1 fmt';     Args = @('fmt', '--all', '--', '--check') },
        @{ Name = '2 clippy';  Args = @('clippy', '--all-targets', '--all-features', '-j', '1', '--', '-D', 'warnings') },
        @{ Name = '3 test';    Args = @('test', '--all-features', '--no-fail-fast', '-j', '1') },
        @{ Name = '4 doc';     Args = @('test', '--doc', '-j', '1') },
        @{ Name = '5 release'; Args = @('build', '--release', '--workspace', '-j', '1') },
        @{ Name = '6 doc-build'; Args = @('doc', '--no-deps', '--workspace', '-j', '1') },
        @{ Name = '7 topology'; Args = @('test', '-p', 'uai-core', '--lib', 'topology', '-j', '1') },
        @{ Name = '8 evidence'; Args = @('test', '-p', 'uai-core', '--lib', 'evidence::', '-j', '1') },
        @{ Name = '9 version'; Exe = $pwshExe; Args = @('-NoProfile', '-File', $versionSyncScript, '-RepoRoot', $RepoRoot) }
    )

    $results = @()
    foreach ($g in $gates) {
        if ($Only.Count -gt 0 -and ($Only -notcontains $g.Name)) { continue }
        Write-Host ''
        Write-Host "===== GATE $($g.Name) ====="
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        # ⚠️ **不要**用 `$out = & $Cargo @($g.Args) 2>&1` 把子进程输出捕获进
        # PowerShell 变量 —— 实测会让 cargo **死锁**：进程停在 2 线程、CPU 冻结、
        # **无任何 rustc 子进程**，且 `CARGO_HOME/.package-cache` 与 target 目录的
        # 锁文件**均未被占用**（⇒ 不是资源竞争，是管道捕获本身）；
        # 同一命令直通（`| Tee-Object`）则正常跑完。
        # 改为把输出重定向到**文件**（无管道、无读者依赖）后再取尾部。
        $gateLog = Join-Path $gateLogDir ('gate-{0}.log' -f ($g.Name -replace '\s', '-'))
        $exe = if ($g.ContainsKey('Exe') -and $g.Exe) { $g.Exe } else { $Cargo }
        & $exe @($g.Args) *> $gateLog
        $code = $LASTEXITCODE
        $sw.Stop()
        $seconds = [math]::Round($sw.Elapsed.TotalSeconds, 1)
        if (Test-Path $gateLog) {
            Get-Content $gateLog -Tail 25 | ForEach-Object { Write-Host $_ }
        }
        Write-Host "EXIT=$code  SECONDS=$seconds"
        $results += [pscustomobject]@{ Gate = $g.Name; Exit = $code; Seconds = $seconds }
    }

    Write-Host ''
    Write-Host '===== RESULT TABLE ====='
    $results | Format-Table -AutoSize | Out-String | Write-Host
    $failed = @($results | Where-Object { $_.Exit -ne 0 })
    if ($failed.Count -gt 0) {
        Write-Host "FAILED GATES: $($failed.Count) / $($results.Count)"
        exit 1
    }
    Write-Host "ALL GATES PASSED: $($results.Count) / $($results.Count)"
    exit 0
}
finally {
    Pop-Location
}
