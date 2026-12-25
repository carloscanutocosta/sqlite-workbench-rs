# Scripts de Utilidade — SQLite Workbench RS

Este diretório contém scripts PowerShell para automatizar tarefas de compilação, backup e restauro do ambiente de trabalho.

## Compilação (Build)

### `build_release.ps1`
Gera o executável otimizado para produção.
- Aplica LTO (Link Time Optimization) e *strip* para reduzir significativamente o tamanho do binário.
- Copia o executável resultante para a pasta `dist/` com um carimbo de data/hora (*timestamp*).
- Efetua a limpeza automática da pasta `dist/`, mantendo apenas os últimos 5 binários gerados.

### `build_debug.ps1`
Gera o executável de desenvolvimento.
- Compilação rápida sem otimizações de performance.
- Ideal para depuração e ciclos rápidos de desenvolvimento.

---

## Cópia e restauro

### `backup.ps1`

Atualiza duas cópias do repositório:

- **SSD externo:** árvore de ficheiros navegável, por omissão em `E:\Backup\Projetos\apps\sqlite-workbench-rs`. Usa `robocopy` para copiar ficheiros novos ou alterados. Não apaga ficheiros que já só existam no destino e não mantém versões locais de ficheiros alterados.
- **Google Drive:** snapshots incrementais, deduplicados e cifrados pelo `restic`, enviados diretamente pela API do Drive através do `rclone`. Mantém todos os snapshots; não faz `forget` nem `prune`.

Inclui a árvore toda, incluindo `.git/`, `.githooks/`, `.github/`, `.vscode/`, `.tmp/` e ficheiros ignorados pelo Git. Exclui, em qualquer nível, as pastas regeneráveis `target`, `dist`, `build`, `node_modules`, `venv*`, `.venv*` e `__pycache__` (a lista está em `backup-comum.ps1`; não se aplica dentro de `.git/`).

No SSD, `.git/` é a única pasta **espelhada**: o que desaparece na origem desaparece na cópia, porque referências antigas fariam o Git restaurado apontar para commits errados. O histórico anterior fica nos snapshots do Drive. Se `.git/` não parecer íntegro, o script para sem copiar nada.

A cópia no SSD não é cifrada pelo script e pode conter ficheiros locais sensíveis. Cifrar o disco inteiro é opcional; a cópia do Drive é sempre cifrada pelo restic.

O SSD é atualizado antes do Drive. Se o Drive falhar, a cópia local fica feita, mas o script termina com erro e indica que o backup 3-2-1 ficou incompleto.

Requer `restic`, `rclone` e `robocopy` no `PATH`. O remote rclone predefinido é `gdrive`; o caminho predefinido no Drive é `backups/projetos/apps/sqlite-workbench-rs`, correspondente a `G:\O meu disco\backups\projetos\apps\sqlite-workbench-rs`. Se o remote tiver outro nome, indica-o com `-RcloneRemote`.

Antes de executar:

1. Configura o remote do Google Drive com `rclone config` ([documentação oficial](https://rclone.org/drive/)).
2. Cria o repositório restic uma vez, apenas se o destino do Drive estiver vazio:

   ```powershell
   $env:RESTIC_PASSWORD_FILE = "C:\caminho\seguro\restic-password.txt"
   restic -r "rclone:gdrive:backups/projetos/apps/sqlite-workbench-rs" init
   ```

3. Mantém o ficheiro da palavra-passe fora do repositório e guarda uma cópia segura da palavra-passe num gestor de palavras-passe. Sem ela, não é possível recuperar os dados cifrados.
4. Executa o backup:

   ```powershell
   .\scripts\backup.ps1
   ```

Para outro destino local, remote rclone ou caminho no Drive, usa `-Path`, `-RcloneRemote` e `-GoogleDrivePath`. O script verifica primeiro se consegue abrir o repositório restic; não o inicializa nem substitui automaticamente.

Se a configuração do rclone estiver cifrada, define `RCLONE_CONFIG_PASS` antes de executar: o rclone é arrancado pelo restic e não consegue pedir a palavra-passe no ecrã. No PowerShell 7, só para a sessão atual:

```powershell
$env:RCLONE_CONFIG_PASS = Read-Host "Palavra-passe do rclone" -MaskInput
```

Não guardes segredos no script nem no repositório. A documentação atual do rclone recomenda configurar um Client ID OAuth próprio, pois o Client ID partilhado está a ser retirado em 2026. No Linux ou macOS, configura o rclone nesse sistema e usa a mesma palavra-passe restic para restaurar do Drive. O acesso ao SSD depende do sistema de ficheiros e da solução de cifragem integral usada.

### Recuperar ficheiros

- **Do SSD:** os ficheiros estão numa árvore normal. Num computador sem o repositório, copia a pasta do SSD para o disco.
- **Do Google Drive, sem o repositório (também em Linux e macOS):** instala `restic` e `rclone`, configura o remote com `rclone config` e corre:

  ```bash
  export RESTIC_PASSWORD_FILE=/caminho/absoluto/restic-password.txt
  restic -r rclone:gdrive:backups/projetos/apps/sqlite-workbench-rs restore latest --target ~/restauro
  ```

  Para um só ficheiro ou pasta, acrescenta `--include /caminho/no/repositorio`.
- **Depois de restaurar em Linux ou macOS**, na pasta restaurada:

  ```bash
  bash scripts/restore-unix-modes.sh
  git config core.filemode true
  git config core.ignorecase false   # só no Linux
  ```

  O primeiro comando repõe os modos registados no índice do Git e dá `+x` aos `.sh` não versionados. Os outros dois corrigem definições que o `.git/` traz do Windows.

### `restore.ps1`

Escolhe interativamente entre o SSD externo, Google Drive ou backups legados. Também aceita `-Source SSD`, `-Source GoogleDrive` ou `-Source Legacy`.

- `-ItemPath` seleciona um caminho relativo, como `src\db.rs`; vazio restaura a árvore completa.
- Para o Google Drive, `-Snapshot` seleciona um snapshot pelo ID ou prefixo único; sem esse parâmetro, o script apresenta a lista.
- Por omissão, restaura para uma pasta de preparação nova em `%TEMP%` e não altera o repositório atual. `-DestinationPath` permite escolher outra pasta vazia.
- `-ApplyToRepository` pede confirmação, guarda primeiro o estado atual numa pasta local nova (por omissão em `%LOCALAPPDATA%\sqlite-workbench-rs\antes-do-restauro`, ou a indicada em `-SafetyPath`) e só depois aplica a preparação. Não toca no SSD nem no Drive. A aplicação substitui ficheiros correspondentes e não apaga ficheiros que só existam no repositório, exceto em `.git/`, que fica igual ao do backup. Essas pastas de segurança não são apagadas automaticamente.
- `-Source Legacy` mantém o restauro de backups antigos com carimbo temporal, localizados por `-Path`.

## Notas de Execução

- Certifica-te que a política de execução do PowerShell permite scripts (`Set-ExecutionPolicy RemoteSigned -Scope CurrentUser`).
- Os scripts de build requerem que o `cargo` (Rust) esteja instalado e acessível no PATH.

---
*Último build realizado em:* ---

---
*© 2025 Normordis — SQLite Workbench RS*