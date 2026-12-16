# Compila Gamepad Mapper in modalità release e copia l'eseguibile nella cartella "dist".
#
# Uso (da PowerShell, nella cartella del progetto):
#   .\build.ps1            -> compila in release
#   .\build.ps1 -DebugBuild -> compila in debug (con console per i messaggi)
#   .\build.ps1 -Run       -> compila e avvia il programma
#   .\build.ps1 -Clean     -> cancella i file di compilazione precedenti prima di compilare
#
# Se Windows blocca lo script, eseguilo così:
#   powershell -ExecutionPolicy Bypass -File .\build.ps1

param(
    [switch]$DebugBuild,
    [switch]$Run,
    [switch]$Clean
)

$ErrorActionPreference = 'Stop'
Set-Location -Path $PSScriptRoot

function Write-Step($msg) { Write-Host "==> $msg" -ForegroundColor Cyan }
function Write-Ok($msg)   { Write-Host "    $msg" -ForegroundColor Green }
function Write-Warn($msg) { Write-Host "    $msg" -ForegroundColor Yellow }
function Fail($msg) {
    Write-Host ""
    Write-Host "ERRORE: $msg" -ForegroundColor Red
    Write-Host ""
    Read-Host "Premi Invio per chiudere" | Out-Null
    exit 1
}

# --- 1. Rust / cargo -------------------------------------------------------
Write-Step "Controllo di Rust"

# Aggiunge la cartella standard di cargo al PATH di questa sessione,
# utile se Rust è appena stato installato e il terminale non è stato riaperto.
$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if ((Test-Path $cargoBin) -and ($env:Path -notlike "*$cargoBin*")) {
    $env:Path = "$cargoBin;$env:Path"
}

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Warn "Rust (cargo) non è installato."
    $answer = Read-Host "Vuoi installarlo adesso con rustup? (s/n)"
    if ($answer -notmatch '^[sSyY]') {
        Fail "Installa Rust da https://rustup.rs e poi rilancia lo script."
    }

    if (Get-Command winget -ErrorAction SilentlyContinue) {
        Write-Step "Installazione di Rust con winget"
        winget install --id Rustlang.Rustup -e --accept-source-agreements --accept-package-agreements
    } else {
        Write-Step "Download di rustup-init.exe da https://win.rustup.rs"
        $installer = Join-Path $env:TEMP "rustup-init.exe"
        Invoke-WebRequest -Uri "https://win.rustup.rs/x86_64" -OutFile $installer -UseBasicParsing
        & $installer -y
    }

    if (Test-Path $cargoBin) { $env:Path = "$cargoBin;$env:Path" }
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        Fail "Installazione completata ma cargo non è ancora visibile. Chiudi e riapri PowerShell, poi rilancia lo script."
    }
}
Write-Ok (& cargo --version)

# --- 2. Strumenti di compilazione C++ (linker MSVC) -------------------------
Write-Step "Controllo dei Build Tools di Visual Studio"

function Test-VcTools {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer\vswhere.exe"
    if (-not (Test-Path $vswhere)) { return $false }
    $vc = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    return [bool]$vc
}

$hostTriple = (& rustc -vV | Select-String '^host:').ToString().Split(' ')[1]
if ($hostTriple -like '*msvc*') {
    if (Test-VcTools) {
        Write-Ok "Build Tools trovati"
    } else {
        Write-Warn "Mancano i Build Tools di Visual Studio (C++): senza, Rust non trova link.exe."
        Write-Warn "Sono gratuiti (circa 2-3 GB). Windows chiederà il permesso di amministratore."
        $answer = Read-Host "Vuoi installarli adesso? (s/n)"
        if ($answer -notmatch '^[sSyY]') {
            Fail "Installa 'Build Tools per Visual Studio' con il carico di lavoro 'Sviluppo di applicazioni desktop con C++' da https://visualstudio.microsoft.com/visual-cpp-build-tools/ e rilancia lo script."
        }

        $vsArgs = "--wait --passive --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
        if (Get-Command winget -ErrorAction SilentlyContinue) {
            Write-Step "Installazione dei Build Tools con winget (può richiedere 10-20 minuti)"
            winget install --id Microsoft.VisualStudio.2022.BuildTools -e --accept-source-agreements --accept-package-agreements --override $vsArgs
        } else {
            Write-Step "Download del programma di installazione dei Build Tools"
            $vsInstaller = Join-Path $env:TEMP "vs_BuildTools.exe"
            Invoke-WebRequest -Uri "https://aka.ms/vs/17/release/vs_BuildTools.exe" -OutFile $vsInstaller -UseBasicParsing
            Write-Step "Installazione dei Build Tools (può richiedere 10-20 minuti)"
            Start-Process -FilePath $vsInstaller -ArgumentList $vsArgs -Verb RunAs -Wait
        }

        if (-not (Test-VcTools)) {
            Fail "I Build Tools non risultano installati. Se l'installazione è ancora in corso aspetta che finisca, poi riavvia il PC e rilancia lo script."
        }
        Write-Ok "Build Tools installati"
    }
} else {
    Write-Ok "Toolchain $hostTriple"
}

# --- 3. Compilazione --------------------------------------------------------
if ($Clean) {
    Write-Step "Pulizia dei file di compilazione"
    & cargo clean
}

$buildProfile = if ($DebugBuild) { "debug" } else { "release" }
Write-Step "Compilazione in modalità $buildProfile (la prima volta richiede qualche minuto)"

$cargoArgs = @("build")
if (-not $DebugBuild) { $cargoArgs += "--release" }

$sw = [System.Diagnostics.Stopwatch]::StartNew()
& cargo @cargoArgs
if ($LASTEXITCODE -ne 0) {
    Fail "La compilazione non è riuscita (codice $LASTEXITCODE). Guarda i messaggi qui sopra."
}
$sw.Stop()
Write-Ok ("Compilato in {0:N0} secondi" -f $sw.Elapsed.TotalSeconds)

# --- 4. Copia dell'eseguibile in dist\ -------------------------------------
$exe = Join-Path $PSScriptRoot "target\$buildProfile\gamepad_mapper.exe"
if (-not (Test-Path $exe)) { Fail "Eseguibile non trovato: $exe" }

$dist = Join-Path $PSScriptRoot "dist"
New-Item -ItemType Directory -Force -Path $dist | Out-Null

$target = Join-Path $dist "GamepadMapper.exe"
try {
    Copy-Item $exe $target -Force
} catch {
    Fail "Non riesco a sovrascrivere $target. Il programma è aperto? Chiudilo (anche dalla tray) e riprova."
}

$sizeMb = (Get-Item $target).Length / 1MB
Write-Step "Fatto"
Write-Ok ("Eseguibile: {0} ({1:N1} MB)" -f $target, $sizeMb)

# --- 5. Avvio facoltativo ---------------------------------------------------
if ($Run) {
    Write-Step "Avvio di Gamepad Mapper"
    Start-Process $target
}
