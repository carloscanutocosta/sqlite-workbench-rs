# 0006 Separar backups local e remoto

- Estado: aceite (2026-12-25); a retirar, ver «Atualização»
- Decisores: Carlos Costa

## Contexto

O backup tem de manter três cópias: a origem, uma cópia local num SSD externo e uma cópia fora do local. A cópia no SSD deve permitir recuperar ficheiros individualmente sem uma ferramenta especial; a cópia no Google Drive deve ser cifrada antes do envio. A árvore inclui ficheiros ignorados pelo Git e `.tmp/`, exceto as pastas regeneráveis (`target`, `dist`, `build`, `node_modules`, `venv*`, `.venv*`, `__pycache__`).

O projeto também contém scripts executáveis versionados. O Git regista o modo executável como `100755`, mas uma cópia feita pelo Windows não transporta diretamente o bit Unix `-x`.

As ferramentas são executáveis externos, não dependências Rust do projeto. As versões consultadas foram restic 0.20.0 (BSD-2-Clause) e rclone 1.76.1 (MIT); ambas têm versões para Windows, Linux e macOS.

## Opções consideradas

1. Árvore local via `robocopy` e snapshots remotos com `restic` através do `rclone` — ficheiros locais diretamente navegáveis; snapshots remotos incrementais, deduplicados e cifrados. A cópia local não guarda versões antigas.
2. Repositórios restic nos dois destinos — mantém snapshots nos dois destinos, mas ambos exigem restic para recuperar ficheiros e a cópia local fica cifrada apesar da cifragem integral do SSD.
3. Arquivos GNU tar incrementais — poupam espaço, mas o restauro depende da sequência de arquivos e o formato incremental pode não ser compatível com o `tar` BSD por omissão no macOS.

## Decisão

Manter uma árvore normal no SSD externo, atualizada sem eliminar ficheiros de destino (exceto em `.git/`, que é espelhado para não misturar referências antigas com novas), e snapshots cifrados no Google Drive com restic e rclone. O restauro prepara primeiro os dados numa pasta nova; a aplicação ao repositório atual exige confirmação e uma cópia local do estado atual, independente do SSD e do Drive. Um helper POSIX reaplica os modos executáveis dos ficheiros versionados a partir do índice Git.

## Consequências

- Positivas: recuperar ficheiros individuais do SSD sem descompactar um arquivo; escolher um snapshot do Drive; preparação sem sobrescrever o repositório atual; cópia remota cifrada e acessível em Windows, Linux e macOS com restic, rclone e a palavra-passe.
- Negativas / custos: a cópia local não tem histórico de versões; não é cifrada, salvo se o disco o for; os modos Unix de ficheiros não versionados perdem-se (o helper só repõe `+x` nos `.sh`); sem retenção automática, os snapshots do Drive acumulam-se.
- O que passa a ser verificado: sintaxe PowerShell e Bash; cópia local de teste sem escrita nos destinos reais; filtros de exclusão do restic com dados sintéticos.

## Atualização (2026-12-25)

Decidido retirar do repositório os scripts de backup e restauro (#55). São configuração pessoal de quem mantém o projeto, não servem a quem contribui e duplicam uma ferramenta pessoal que já copia todos os projetos. Os scripts mantêm-se até o restauro deste projeto ser provado a partir dessa ferramenta; nessa altura, este registo passa a substituído.

## Referências

- [Microsoft Robocopy](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/robocopy)
- [Restic: cópias incrementais](https://restic.readthedocs.io/en/stable/040_backup.html)
- [Restic: cifragem](https://restic.readthedocs.io/en/stable/070_encryption.html)
- [Restic: restauro de ficheiros](https://restic.readthedocs.io/en/stable/050_restore.html)
- [GNU tar: backups incrementais](https://www.gnu.org/software/tar/manual/html_node/Incremental-Dumps.html)
- [Restic 0.20.0](https://github.com/restic/restic/releases/tag/v0.20.0) · [licença BSD-2-Clause](https://github.com/restic/restic/blob/master/LICENSE)
- [rclone 1.76.1](https://github.com/rclone/rclone/releases/tag/v1.76.1) · [licença MIT](https://github.com/rclone/rclone/blob/master/COPYING)
