# ============================================================
# Restore — SQLite Workbench RS
# Recupera de SSD, Google Drive ou backups legados.
# Por omissão, restaura para uma pasta de preparação.
# ============================================================

[CmdletBinding(SupportsShouldProcess = $true, ConfirmImpact = "High")]
param (
    [string]$Source = "",
    [string]$SsdPath = "E:\Backup\Projetos\apps\sqlite-workbench-rs",
    [string]$RcloneRemote = "gdrive",
    [string]$GoogleDrivePath = "backups/projetos/apps/sqlite-workbench-rs",
    [string]$ItemPath = "",
    [string]$Snapshot = "",
    [string]$DestinationPath = "",
    [switch]$ApplyToRepository,
    [string]$SafetyPath = "",
    [string]$Path = "D:\Backup\sqlite_workbench"
)

$ErrorActionPreference = "Stop"
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
. (Join-Path $PSScriptRoot "backup-comum.ps1")

# Cópia do estado atual numa pasta local nova: não depende do SSD nem do Drive
# e não altera os backups existentes.
function Save-CurrentState {
    $safety = if ([string]::IsNullOrWhiteSpace($SafetyPath)) {
        $stamp = Get-Date -Format "yyyyMMdd-HHmmss-fff"
        Join-Path $env:LOCALAPPDATA "sqlite-workbench-rs\antes-do-restauro\$stamp"
    } else {
        [System.IO.Path]::GetFullPath($SafetyPath)
    }
    $prefix = $repoRoot.TrimEnd("\") + "\"
    if (($safety.TrimEnd("\") + "\").StartsWith($prefix, [System.StringComparison]::OrdinalIgnoreCase)) {
        throw "SafetyPath não pode estar dentro do repositório."
    }
    if ((Test-Path -LiteralPath $safety) -and @(Get-ChildItem -LiteralPath $safety -Force).Count -gt 0) {
        throw "SafetyPath já existe e não está vazio: $safety"
    }
    Write-Host "A guardar o estado atual em $safety ..." -ForegroundColor Yellow
    Copy-ProjectTree -Source $repoRoot -Destination $safety
}

if ([string]::IsNullOrWhiteSpace($Source)) {
    Write-Host "Origem do restauro:"
    Write-Host "  [1] SSD externo"
    Write-Host "  [2] Google Drive"
    Write-Host "  [3] Backup legado"
    $sourceChoice = Read-Host "Escolhe 1, 2 ou 3"
    $Source = switch ($sourceChoice) {
        "1" { "SSD" }
        "2" { "GoogleDrive" }
        "3" { "Legacy" }
        default { throw "Escolha inválida: $sourceChoice" }
    }
}

if ($Source -notin @("SSD", "GoogleDrive", "Legacy")) {
    throw "Origem inválida '$Source'. Usa SSD, GoogleDrive ou Legacy."
}

if ($Source -eq "Legacy") {
    $backupsDir = $Path
    $drive = Split-Path $backupsDir -Qualifier
    if ($drive -and -not (Test-Path -LiteralPath $drive)) {
        throw "O disco '$drive' não está acessível."
    }

    if (-not (Test-Path -LiteralPath $backupsDir)) {
        Write-Host "Não existe um backup legado em $backupsDir."
        return
    }

    $backups = @(Get-ChildItem -LiteralPath $backupsDir -Directory |
        Sort-Object LastWriteTime -Descending)
    if ($backups.Count -eq 0) {
        Write-Host "Nenhum backup legado disponível."
        return
    }

    Write-Host "Backups legados disponíveis:"
    for ($i = 0; $i -lt $backups.Count; $i++) {
        Write-Host ("  [{0}] {1} ({2:yyyy-MM-dd HH:mm})" -f ($i + 1), $backups[$i].Name, $backups[$i].LastWriteTime)
    }

    $choice = Read-Host "Escolhe o número do backup (ENTER para cancelar)"
    if ([string]::IsNullOrWhiteSpace($choice)) {
        Write-Host "Operação cancelada."
        return
    }
    if ($choice -notmatch "^\d+$" -or [int]$choice -lt 1 -or [int]$choice -gt $backups.Count) {
        throw "Número de backup inválido: $choice"
    }

    $selected = $backups[[int]$choice - 1]
    $confirm = Read-Host "Restaurar $($selected.Name) sobre as definições e o executável atuais? (S/N)"
    if ($confirm -notmatch "^[Ss]$") {
        Write-Host "Operação cancelada."
        return
    }

    Save-CurrentState

    $restored = 0
    foreach ($file in @("settings.json", "favorites.json", "history.json")) {
        $sourceFile = Join-Path $selected.FullName $file
        if (Test-Path -LiteralPath $sourceFile -PathType Leaf) {
            Copy-Item -LiteralPath $sourceFile -Destination $repoRoot -Force
            Write-Host "  [OK] $file"
            $restored++
        }
    }

    $sourceExe = Join-Path $selected.FullName "sqlite-workbench-rs.exe"
    if (Test-Path -LiteralPath $sourceExe -PathType Leaf) {
        $releaseDir = Join-Path $repoRoot "target\release"
        New-Item -ItemType Directory -Path $releaseDir -Force | Out-Null
        Copy-Item -LiteralPath $sourceExe -Destination $releaseDir -Force
        Write-Host "  [OK] sqlite-workbench-rs.exe"
        $restored++
    }

    Write-Host "Restauro legado concluído: $restored ficheiro(s)."
    return
}

if ($ItemPath -eq ".") {
    $ItemPath = ""
}
if (-not [string]::IsNullOrWhiteSpace($ItemPath)) {
    if ([System.IO.Path]::IsPathRooted($ItemPath)) {
        throw "ItemPath tem de ser relativo à raiz do repositório."
    }
    $ItemPath = $ItemPath.Replace("/", "\").Trim("\")
    if ($ItemPath.Split("\") -contains ".." -or $ItemPath.Contains(":")) {
        throw "ItemPath não pode sair da raiz do repositório."
    }
    $segments = $ItemPath.Split("\")
    if ($segments[0] -ine ".git" -and @($segments | Where-Object { Test-RegenerableName $_ }).Count -gt 0) {
        throw "'$ItemPath' é regenerável e não faz parte do backup."
    }
}

if ([string]::IsNullOrWhiteSpace($DestinationPath)) {
    $DestinationPath = Join-Path ([System.IO.Path]::GetTempPath()) (
        "sqlite-workbench-restore-" + (Get-Date -Format "yyyyMMdd-HHmmss-fff")
    )
}
$restorePath = [System.IO.Path]::GetFullPath($DestinationPath)
$restorePathTrimmed = $restorePath.TrimEnd("\")
$repoPathTrimmed = $repoRoot.TrimEnd("\")
$restorePrefix = $restorePathTrimmed + "\"
$repoPrefix = $repoPathTrimmed + "\"
if ($restorePathTrimmed.Equals($repoPathTrimmed, [System.StringComparison]::OrdinalIgnoreCase) -or
    $restorePathTrimmed.StartsWith($repoPrefix, [System.StringComparison]::OrdinalIgnoreCase) -or
    $repoPathTrimmed.StartsWith($restorePrefix, [System.StringComparison]::OrdinalIgnoreCase)) {
    throw "O destino de preparação não pode ser o repositório atual nem estar dentro dele."
}

function Initialize-RestoreDestination {
    if (Test-Path -LiteralPath $restorePath) {
        if (-not (Test-Path -LiteralPath $restorePath -PathType Container) -or
            @(Get-ChildItem -LiteralPath $restorePath -Force).Count -gt 0) {
            throw "O destino de preparação já existe e não está vazio: $restorePath"
        }
    } else {
        New-Item -ItemType Directory -Path $restorePath -Force | Out-Null
    }
}

if ($Source -eq "SSD") {
    $ssdRoot = [System.IO.Path]::GetFullPath($SsdPath)
    if (-not (Test-Path -LiteralPath $ssdRoot -PathType Container)) {
        throw "A pasta de backup do SSD não está acessível: $ssdRoot"
    }

    $ssdPathTrimmed = $ssdRoot.TrimEnd("\")
    $ssdPrefix = $ssdPathTrimmed + "\"
    if ($restorePathTrimmed.Equals($ssdPathTrimmed, [System.StringComparison]::OrdinalIgnoreCase) -or
        $restorePathTrimmed.StartsWith($ssdPrefix, [System.StringComparison]::OrdinalIgnoreCase) -or
        $ssdPathTrimmed.StartsWith($restorePrefix, [System.StringComparison]::OrdinalIgnoreCase)) {
        throw "O destino de preparação não pode ser o SSD de origem nem estar dentro dele."
    }

    $sourceItem = if ([string]::IsNullOrWhiteSpace($ItemPath)) {
        $ssdRoot
    } else {
        Join-Path $ssdRoot $ItemPath
    }
    if (-not (Test-Path -LiteralPath $sourceItem)) {
        throw "O caminho não existe na cópia do SSD: $ItemPath"
    }

    Initialize-RestoreDestination

    if (Test-Path -LiteralPath $sourceItem -PathType Container) {
        $destinationItem = if ([string]::IsNullOrWhiteSpace($ItemPath)) {
            $restorePath
        } else {
            Join-Path $restorePath $ItemPath
        }
        New-Item -ItemType Directory -Path $destinationItem -Force | Out-Null

        $robocopyArguments = @(
            $sourceItem,
            $destinationItem,
            "/E",
            "/COPY:DAT",
            "/DCOPY:DAT",
            "/R:2",
            "/W:2"
        ) + $RobocopyQuiet
        & robocopy @robocopyArguments
        $copyExitCode = $LASTEXITCODE
        if ($copyExitCode -ge 8) {
            throw "O restauro do SSD para a pasta de preparação falhou (código Robocopy $copyExitCode)."
        }
    } else {
        $destinationItem = Join-Path $restorePath $ItemPath
        $destinationParent = Split-Path -Parent $destinationItem
        New-Item -ItemType Directory -Path $destinationParent -Force | Out-Null
        Copy-Item -LiteralPath $sourceItem -Destination $destinationItem
    }
} else {
    foreach ($commandName in @("restic", "rclone")) {
        if (-not (Get-Command -Name $commandName -CommandType Application -ErrorAction SilentlyContinue)) {
            throw "Não foi encontrado '$commandName'. Instala-o e confirma que está no PATH."
        }
    }

    $passwordFile = $env:RESTIC_PASSWORD_FILE
    if ([string]::IsNullOrWhiteSpace($passwordFile) -or
        -not [System.IO.Path]::IsPathRooted($passwordFile) -or
        -not (Test-Path -LiteralPath $passwordFile -PathType Leaf)) {
        throw "Define RESTIC_PASSWORD_FILE para um ficheiro de palavra-passe existente, fora do repositório."
    }
    $passwordFullPath = [System.IO.Path]::GetFullPath($passwordFile)
    if ($passwordFullPath.StartsWith($repoRoot.TrimEnd("\") + "\",
        [System.StringComparison]::OrdinalIgnoreCase)) {
        throw "O ficheiro da palavra-passe não pode estar dentro do repositório."
    }

    if ($RcloneRemote -notmatch "^[A-Za-z0-9._-]+$") {
        throw "Nome de remote rclone inválido: $RcloneRemote"
    }
    $GoogleDrivePath = $GoogleDrivePath.Replace("\", "/").Trim("/")
    if ([string]::IsNullOrWhiteSpace($GoogleDrivePath) -or
        $GoogleDrivePath.Contains(":") -or
        $GoogleDrivePath.Split("/") -contains "..") {
        throw "O caminho do Google Drive tem de ser relativo ao remote e não pode conter '..'."
    }

    $resticRepository = "rclone:{0}:{1}" -f $RcloneRemote, $GoogleDrivePath
    $snapshotJson = & restic -r $resticRepository snapshots --json
    $snapshotExitCode = $LASTEXITCODE
    if ($snapshotExitCode -ne 0) {
        throw "Não foi possível ler os snapshots do Google Drive. Confirma o remote, a autenticação e a palavra-passe."
    }

    # No Windows PowerShell 5.1, ConvertFrom-Json só se enumera depois de atribuído.
    $parsedSnapshots = $snapshotJson | ConvertFrom-Json
    $snapshots = @($parsedSnapshots | Sort-Object { [DateTime]$_.time } -Descending)
    if ($snapshots.Count -eq 0) {
        throw "O repositório do Google Drive não contém snapshots."
    }

    if ([string]::IsNullOrWhiteSpace($Snapshot)) {
        Write-Host "Snapshots do Google Drive:"
        for ($i = 0; $i -lt $snapshots.Count; $i++) {
            $shortId = $snapshots[$i].id.Substring(0, [Math]::Min(8, $snapshots[$i].id.Length))
            $snapshotTime = ([DateTime]$snapshots[$i].time).ToLocalTime()
            Write-Host ("  [{0}] {1}  {2:yyyy-MM-dd HH:mm:ss}  {3}" -f ($i + 1), $shortId, $snapshotTime, $snapshots[$i].hostname)
        }
        $snapshotChoice = Read-Host "Escolhe o número do snapshot"
        if ($snapshotChoice -notmatch "^\d+$" -or [int]$snapshotChoice -lt 1 -or [int]$snapshotChoice -gt $snapshots.Count) {
            throw "Número de snapshot inválido: $snapshotChoice"
        }
        $selectedSnapshot = $snapshots[[int]$snapshotChoice - 1]
    } else {
        $matchingSnapshots = @($snapshots | Where-Object { $_.id.StartsWith($Snapshot, [System.StringComparison]::OrdinalIgnoreCase) })
        if ($matchingSnapshots.Count -ne 1) {
            throw "O prefixo de snapshot '$Snapshot' não identifica exatamente um snapshot."
        }
        $selectedSnapshot = $matchingSnapshots[0]
    }

    Initialize-RestoreDestination

    $resticArguments = @(
        "-r", $resticRepository,
        "restore", $selectedSnapshot.id,
        "--target", $restorePath
    )
    if (-not [string]::IsNullOrWhiteSpace($ItemPath)) {
        $resticArguments += @("--include", ("/" + $ItemPath.Replace("\", "/")))
    }

    & restic @resticArguments
    $restoreExitCode = $LASTEXITCODE
    if ($restoreExitCode -ne 0) {
        throw "O restauro do Google Drive falhou (código restic $restoreExitCode). A pasta de preparação foi mantida: $restorePath"
    }
    if (-not [string]::IsNullOrWhiteSpace($ItemPath) -and
        -not (Test-Path -LiteralPath (Join-Path $restorePath $ItemPath))) {
        throw "O snapshot não contém '$ItemPath'. A pasta de preparação foi mantida: $restorePath"
    }
}

Write-Host ""
Write-Host "Restauro preparado em: $restorePath" -ForegroundColor Green

if ($ApplyToRepository) {
    $applyDescription = if ([string]::IsNullOrWhiteSpace($ItemPath)) {
        "aplicar o restauro completo, substituindo ficheiros correspondentes"
    } else {
        "aplicar '$ItemPath', substituindo o ficheiro ou pasta correspondente"
    }

    if ($PSCmdlet.ShouldProcess($repoRoot, $applyDescription)) {
        Save-CurrentState

        $stagedItem = $restorePath
        $repositoryItem = $repoRoot
        if (-not [string]::IsNullOrWhiteSpace($ItemPath)) {
            $stagedItem = Join-Path $restorePath $ItemPath
            $repositoryItem = Join-Path $repoRoot $ItemPath
        }
        if ($ItemPath -ieq ".git") {
            if (-not (Test-GitDirectory $stagedItem)) {
                throw "O .git restaurado não está íntegro; o repositório não foi alterado."
            }
            & robocopy $stagedItem $repositoryItem /MIR /COPY:DAT /DCOPY:DAT /R:2 /W:2 @RobocopyQuiet
            if ($LASTEXITCODE -ge 8) {
                throw "A aplicação do .git falhou (código Robocopy $LASTEXITCODE). A preparação mantém-se em $restorePath"
            }
        } elseif (Test-Path -LiteralPath $stagedItem -PathType Container) {
            Copy-ProjectTree -Source $stagedItem -Destination $repositoryItem
        } else {
            $repositoryParent = Split-Path -Parent $repositoryItem
            New-Item -ItemType Directory -Path $repositoryParent -Force | Out-Null
            Copy-Item -LiteralPath $stagedItem -Destination $repositoryItem -Force
        }

        Write-Host "Restauro aplicado. Os ficheiros que só existiam antes não foram apagados, exceto em .git, que fica igual ao do backup." -ForegroundColor Green
    } else {
        Write-Host "O restauro ficou apenas na pasta de preparação; o repositório atual não foi alterado."
    }
} else {
    Write-Host "O repositório atual não foi alterado."
}
