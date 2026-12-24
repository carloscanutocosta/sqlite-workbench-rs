# Guia de desenvolvimento de SQLite Workbench

Para quem vai alterar o código. Para usar o programa, vê o manual do utilizador (`../user/`); para a configuração e os ficheiros exatos, a referência (`../reference/`). As regras de contribuição estão no [CONTRIBUTING](../../../CONTRIBUTING.md).

## Pré-requisitos

| Ferramenta | Versão | Confirmar | Para quê |
| --- | --- | --- | --- |
| Rust (rustup) | 1.95 ou superior, exigida pelo eframe 0.37 | `rustc --version` | compilar |
| Git; em Windows, o Git Bash | — | `git --version` | o código e o `verificar.sh` |
| cargo-deny | — | `cargo deny --version` | a política de dependências |
| ShellCheck | — | `shellcheck --version` | os scripts `.sh` |
| gitleaks | 8.19 ou superior | `gitleaks version` | procura de segredos (sem ele, o `verificar.sh` usa uma procura simples) |

Em Linux, a compilação precisa também das bibliotecas de sistema do egui; o `release.yml` instala estas no Ubuntu:

```bash
sudo apt-get install -y libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev
```

## Obter o código

```bash
git clone https://github.com/carloscanutocosta/sqlite-workbench-rs.git
cd sqlite-workbench-rs
git config core.hooksPath .githooks   # opcional: verificação rápida antes de cada commit
```

## Compilar e executar

```bash
cargo run             # versão de desenvolvimento
cargo run --release   # versão otimizada, como a das Releases
```

Deves ver: a janela «SQLite Workbench v<versão>», com «Nenhum ficheiro carregado.». As preferências, o histórico e os favoritos ficam na pasta do projeto, fora do Git (`.gitignore`).

Em Windows, os scripts PowerShell de `scripts/` fazem o mesmo e guardam cópias datadas do executável em `dist/` (ver [scripts/README.md](../../../scripts/README.md)).

## Testar

```bash
./scripts/verificar.sh            # tudo, como na CI: fmt, Clippy, testes, cargo deny, segredos, fins de linha
./scripts/verificar.sh --rapido   # o mesmo, sem os testes
cargo test escape_cancels         # um só teste
```

Os testes da interface simulam frames do egui sem abrir janela: estão em `src/app/dialogs_ui.rs`, no módulo `tests`.

## Organização do código

| Caminho | O que contém | Pode depender de |
| --- | --- | --- |
| `src/main.rs` | arranque, janela e ícone | `app` |
| `src/app/` | a interface: um ficheiro por painel ou separador, ações e operações em segundo plano | `db`, `dialogs`, `localization`, egui |
| `src/dialogs.rs` | diálogos de criar tabela, editar registo e o diagrama ER | `db`, egui |
| `src/db.rs` | o `DatabaseManager`: todo o acesso ao SQLite | `rusqlite`; nunca o egui |
| `src/localization.rs` | os textos da interface, em português e em inglês | nada |
| `build.rs` | o ícone do executável de Windows | — |

As regras estão na diretriz de arquitetura (`../../guidelines/arquitetura.md`).

## Fazer uma alteração

1. Abre uma issue e cria o branch `<tipo>/<issue>-<descrição-curta>` a partir do `main` atualizado.
2. Escreve primeiro o teste que falha (diretriz de testes).
3. Corre `./scripts/verificar.sh`.
4. Atualiza a documentação afetada e o `CHANGELOG.md`.
5. Abre o PR com o modelo.

## Publicar uma versão

O workflow `release.yml` publica uma versão quando chega ao GitHub uma etiqueta `v*`. O responsável pelo repositório:

1. Abre o PR da versão, `chore(release): X.Y.Z`, que muda a `version` do `Cargo.toml` e do `Cargo.lock` e passa `## [Não publicado]` do `CHANGELOG.md` a `## [X.Y.Z] — AAAA-MM-DD`.
2. Depois do merge, põe a etiqueta anotada `vX.Y.Z` no commit do `main` e envia-a para o GitHub.
3. O workflow confirma que a etiqueta corresponde à versão do `Cargo.toml`, corre os testes, compila em Windows x64 e Linux x64 e publica a Release com:
   - `sqlite-workbench-rs-X.Y.Z-windows-x64.exe` e `.zip`;
   - `sqlite-workbench-rs-X.Y.Z-linux-x64.tar.gz`;
   - `SHA256SUMS.txt`.

Um PR que muda o `release.yml` compila e testa os pacotes sem os publicar. Uma etiqueta publicada nunca se move: um erro numa versão corrige-se com a seguinte.

## Depurar

- A aplicação não escreve logs. Os erros aparecem na janela, como aviso temporário.
- A versão de desenvolvimento (`cargo run`) abre também a consola, em Windows; a de release não.
- **Pseudolocalização:** `SQLITE_WORKBENCH_PSEUDO=1 cargo run` (Git Bash) ou `$env:SQLITE_WORKBENCH_PSEUDO=1; cargo run` (PowerShell) mostra os textos do catálogo acentuados, mais longos e entre `[!!` e `!!]`. Um texto que aparece normal está fora do catálogo; um que aparece sem o fim está cortado. Só existe na versão de desenvolvimento.

## Problemas conhecidos

| Sintoma | Causa | Solução |
| --- | --- | --- |
| `rustc 1.xx is not supported by the following packages` | Rust anterior ao 1.95 | `rustup update stable` |
| `./scripts/verificar.sh: Permission denied` na CI | o script perdeu a marca de executável (commit feito em Windows) | `git add --chmod=+x scripts/verificar.sh` |
| `FALHOU: ficheiros com CRLF` | um ficheiro de texto gravado com CRLF | grava-o com LF; o `.gitattributes` trata dos próximos |
