# Funções partilhadas por backup.ps1 e restore.ps1.

# Nomes de pastas regeneráveis, excluídas em qualquer nível (aceitam * no fim).
$RegenerableNames = @("target", "dist", "build", "node_modules", "venv*", ".venv*", "__pycache__")

# Robocopy sem a lista de ficheiros e pastas; mantém os erros e o resumo final.
$RobocopyQuiet = @("/NFL", "/NDL", "/NJH", "/NP")

function Test-RegenerableName {
    param ([string]$Name)
    foreach ($pattern in $RegenerableNames) {
        if ($Name -like $pattern) { return $true }
    }
    return $false
}

# Caminhos completos das pastas regeneráveis. Não entra em .git, onde um branch
# chamado, por exemplo, "build/x" é uma pasta que tem de ser copiada.
function Get-RegenerableDirectory {
    param ([string]$Root)
    foreach ($directory in Get-ChildItem -LiteralPath $Root -Directory -Force) {
        if ($directory.Name -eq ".git" -or ($directory.Attributes -band [System.IO.FileAttributes]::ReparsePoint)) {
            continue
        }
        if (Test-RegenerableName $directory.Name) {
            $directory.FullName
        } else {
            Get-RegenerableDirectory -Root $directory.FullName
        }
    }
}

function Test-GitDirectory {
    param ([string]$GitDirectory)
    return (Test-Path -LiteralPath (Join-Path $GitDirectory "HEAD") -PathType Leaf) -and
        (Test-Path -LiteralPath (Join-Path $GitDirectory "objects") -PathType Container)
}

# Copia a árvore sem apagar nada no destino, exceto em .git, que é espelhado:
# referências obsoletas sobrepor-se-iam às novas e o histórico restaurado ficaria errado.
function Copy-ProjectTree {
    param (
        [string]$Source,
        [string]$Destination
    )
    $sourceGit = Join-Path $Source ".git"
    $options = @("/E", "/COPY:DAT", "/DCOPY:DAT", "/R:2", "/W:2") + $RobocopyQuiet
    $excluded = @(Get-RegenerableDirectory -Root $Source)
    $hasGitDirectory = Test-Path -LiteralPath $sourceGit -PathType Container
    if ($hasGitDirectory) {
        if (-not (Test-GitDirectory $sourceGit)) {
            throw "A pasta '$sourceGit' não parece um repositório Git íntegro; não foi copiado nada."
        }
        $excluded += $sourceGit
    }

    $treeArguments = @($Source, $Destination) + $options
    if ($excluded.Count -gt 0) {
        $treeArguments += @("/XD") + $excluded
    }
    & robocopy @treeArguments | Out-Host
    if ($LASTEXITCODE -ge 8) {
        throw "A cópia de '$Source' para '$Destination' falhou (código Robocopy $LASTEXITCODE)."
    }

    if ($hasGitDirectory) {
        & robocopy $sourceGit (Join-Path $Destination ".git") /MIR /COPY:DAT /DCOPY:DAT /R:2 /W:2 @RobocopyQuiet | Out-Host
        if ($LASTEXITCODE -ge 8) {
            throw "A cópia de '$sourceGit' falhou (código Robocopy $LASTEXITCODE)."
        }
    }
}
