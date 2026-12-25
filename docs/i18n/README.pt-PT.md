# SQLite Workbench

> **Português** · **[English](../../README.md)** · **[Français](README.fr.md)**

Aplicação de ambiente de trabalho para explorar e editar bases de dados SQLite, desenvolvida em Rust com [egui](https://github.com/emilk/egui).

## Funcionalidades

- **Abrir bases de dados** — ficheiros `.db`, `.sqlite`, `.sqlite3`
- **Separador Dados** — navegar, filtrar, ordenar e paginar registos; editar, inserir e eliminar registos diretamente
- **Separador Esquema** — visualizar a instrução SQL CREATE de cada tabela
- **Separador Estatísticas** — estatísticas por coluna (total de linhas, nulos, valores únicos, mín/máx/média, valores mais frequentes); exportar para JSON
- **Editor SQL** — executar consultas livres, autocompletar palavras-chave e nomes de tabelas/colunas, atalho Ctrl+Enter, histórico e consultas favoritas
- **Importar CSV** — carregar um ficheiro CSV para uma nova tabela (separador `;`, UTF-8)
- **Exportar CSV / JSON** — exportar a vista atual ou os resultados de uma consulta SQL
- **Criar tabela** — diálogo visual com definição de colunas e suporte a chaves estrangeiras
- **Renomear / eliminar tabelas** — via menu de contexto (clique direito)
- **Vista ERD** — diagrama entidade-relacionamento com tabelas e chaves estrangeiras
- **Compactar** — otimizar e reduzir o tamanho do ficheiro de base de dados (VACUUM), com confirmação
- **Verificar integridade** — encontrar corrupção e chaves estrangeiras partidas, sem alterar o ficheiro
- **Tema Escuro / Claro** — alternável em tempo de execução
- **Interface multilingue** — Português e Inglês

## Instalar

Descarrega a versão mais recente em [Releases](https://github.com/carloscanutocosta/sqlite-workbench-rs/releases): o executável ou um ZIP para Windows, ou um TAR.GZ para Linux, com um `SHA256SUMS.txt` para os confirmar. A aplicação é portátil: extrai o ficheiro e abre o `sqlite-workbench-rs`. Passo a passo: [guia de instalação](../installation-guide.md).

O executável de Windows não tem assinatura digital, por isso o SmartScreen pode mostrar um aviso na primeira vez.

## Usar

Abre uma base de dados em **Ficheiro → Carregar .DB**. As tarefas estão no [manual do utilizador](../manuals/user/).

| Atalho | Ação |
|--------|------|
| `Ctrl+Enter` | Executar consulta SQL |
| `Ctrl` + `+` / `Ctrl` + `-` | Ampliar / reduzir (não fica guardado) |

As definições (idioma, tema, linhas por página) são guardadas em `settings.json`, o histórico de consultas em `history.json` e os favoritos em `favorites.json`, na pasta atual: ao lado do executável, quando o abres com duplo clique.

## Desenvolver

Requer o [Rust](https://rustup.rs/) 1.95 ou superior.

```bash
cargo run --release        # compilar e executar
./scripts/verificar.sh     # o que a CI verifica: fmt, Clippy, testes, cargo deny, segredos
```

Vê o [CONTRIBUTING.md](../../CONTRIBUTING.md) e o [guia de desenvolvimento](../manuals/development/).

## Documentação e decisões

A documentação do projeto está em [docs/](../README.md). As decisões estão em [docs/adr](../adr); o que se prevê fazer está no [ROADMAP](../../ROADMAP.md) e o que mudou no [CHANGELOG](../../CHANGELOG.md).

## Licença

Licenciado ao abrigo da [Licença Pública da União Europeia v1.2](https://interoperable-europe.ec.europa.eu/collection/eupl/eupl-text-eupl-12) (EUPL-1.2).
