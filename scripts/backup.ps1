# ============================================================
# Backup — SQLite Workbench RS
# Cópia local navegável e snapshots cifrados no Google Drive.
# ============================================================

[CmdletBinding()]
param (
    [string]$Path = "E:\Backup\Projetos\apps\sqlite-workbench-rs",
    [string]$RcloneRemote = "gdrive",
    [string]$GoogleDrivePath = "backups/projetos/apps/sqlite-workbench-rs"
)

$ErrorActionPreference = "Stop"
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$localPath = [System.IO.Path]::GetFullPath($Path)
. (Join-Path $PSScriptRoot "backup-comum.ps1")

if ($RcloneRemote -notmatch "^[A-Za-z0-9._-]+$") {
    throw "Nome de remote rclone inválido: $RcloneRemote"
}

$GoogleDrivePath = $GoogleDrivePath.Replace("\", "/").Trim("/")
if ([string]::IsNullOrWhiteSpace($GoogleDrivePath) -or
    $GoogleDrivePath.Contains(":") -or
    $GoogleDrivePath.Split("/") -contains "..") {
    throw "O caminho do Google Drive tem de ser relativo ao remote e não pode conter '..'."
}

$passwordFile = $env:RESTIC_PASSWORD_FILE
if ([string]::IsNullOrWhiteSpace($passwordFile)) {
    throw "Define RESTIC_PASSWORD_FILE para um ficheiro de palavra-passe fora do repositório."
}
if (-not [System.IO.Path]::IsPathRooted($passwordFile) -or
    -not (Test-Path -LiteralPath $passwordFile -PathType Leaf)) {
    throw "RESTIC_PASSWORD_FILE tem de apontar para um ficheiro existente através de um caminho absoluto."
}

$passwordFullPath = [System.IO.Path]::GetFullPath($passwordFile)
$repoPrefix = $repoRoot.TrimEnd("\") + "\"
if ($passwordFullPath.Equals($repoRoot, [System.StringComparison]::OrdinalIgnoreCase) -or
    $passwordFullPath.StartsWith($repoPrefix, [System.StringComparison]::OrdinalIgnoreCase)) {
    throw "O ficheiro da palavra-passe não pode estar dentro do repositório."
}

$sourcePath = $repoRoot.TrimEnd("\")
$destinationPath = $localPath.TrimEnd("\")
$destinationPrefix = $destinationPath + "\"
$sourcePrefix = $sourcePath + "\"
if ($destinationPath.Equals($sourcePath, [System.StringComparison]::OrdinalIgnoreCase) -or
    $destinationPath.StartsWith($sourcePrefix, [System.StringComparison]::OrdinalIgnoreCase) -or
    $sourcePath.StartsWith($destinationPrefix, [System.StringComparison]::OrdinalIgnoreCase)) {
    throw "O destino local não pode ser o repositório, nem estar dentro dele ou conter o repositório."
}

$driveRoot = [System.IO.Path]::GetPathRoot($localPath)
if (-not (Test-Path -LiteralPath $driveRoot)) {
    throw "O disco de destino '$driveRoot' não está acessível. Liga o SSD externo e tenta novamente."
}

foreach ($commandName in @("robocopy", "restic", "rclone")) {
    if (-not (Get-Command -Name $commandName -CommandType Application -ErrorAction SilentlyContinue)) {
        throw "Não foi encontrado '$commandName'. Instala-o e confirma que está no PATH."
    }
}

$resticRepository = "rclone:{0}:{1}" -f $RcloneRemote, $GoogleDrivePath

Write-Host ""
Write-Host "================================================" -ForegroundColor Cyan
Write-Host "  SQLite Workbench RS — BACKUP 3-2-1" -ForegroundColor Cyan
Write-Host "================================================" -ForegroundColor Cyan
Write-Host "  Origem : $repoRoot" -ForegroundColor Gray
Write-Host "  SSD    : $localPath (árvore de ficheiros; sem versões locais)" -ForegroundColor Gray
Write-Host "  Drive  : $resticRepository (snapshots cifrados)" -ForegroundColor Gray
Write-Host "  Exclui : $($RegenerableNames -join ', ') (pastas, em qualquer nível)" -ForegroundColor Gray
Write-Host ""

New-Item -ItemType Directory -Path $localPath -Force | Out-Null

Write-Host ">>> A atualizar a cópia navegável no SSD..." -ForegroundColor Yellow
Copy-ProjectTree -Source $repoRoot -Destination $localPath
Write-Host "  [OK]  Cópia local atualizada." -ForegroundColor Green

$repositoryCheckArgs = @("-r", $resticRepository, "snapshots", "--json")
try {
    & restic @repositoryCheckArgs | Out-Null
    $repositoryCheckExitCode = $LASTEXITCODE
} catch {
    throw "A cópia local no SSD terminou, mas não foi possível abrir o repositório restic do Google Drive. Detalhe: $($_.Exception.Message)"
}
if ($repositoryCheckExitCode -ne 0) {
    throw "A cópia local no SSD terminou, mas não foi possível abrir o repositório restic do Google Drive. Confirma o remote, a autenticação e a palavra-passe; inicializa o repositório apenas se o destino estiver vazio."
}

$resticArguments = @(
    "-r", $resticRepository,
    "backup", ".",
    "--skip-if-unchanged"
)
foreach ($excludedPath in Get-RegenerableDirectory -Root $repoRoot) {
    $resticArguments += @("--exclude", $excludedPath)
}

Write-Host ""
Write-Host ">>> A criar o snapshot cifrado no Google Drive..." -ForegroundColor Yellow
Push-Location $repoRoot
try {
    & restic @resticArguments
    $resticExitCode = $LASTEXITCODE
} catch {
    throw "A cópia local no SSD terminou, mas o backup do Google Drive falhou. Detalhe: $($_.Exception.Message)"
} finally {
    Pop-Location
}
if ($resticExitCode -ne 0) {
    throw "A cópia local no SSD terminou, mas o backup do Google Drive falhou (código restic $resticExitCode)."
}

Write-Host ""
Write-Host "------------------------------------------------" -ForegroundColor Green
Write-Host "  BACKUP CONCLUÍDO — SSD atualizado e Drive verificado" -ForegroundColor Green
Write-Host "------------------------------------------------" -ForegroundColor Green
Write-Host ""
