# Arquitetura de SQLite Workbench

Uma aplicação de _desktop_ num só executável, em Rust com egui, que abre ficheiros SQLite locais. Este documento resume; as decisões estão em [docs/adr/](docs/adr/), e as regras para mexer na estrutura em [docs/guidelines/module-boundaries.md](docs/guidelines/module-boundaries.md).

- Revisto em: 2026-12-08, na versão v0.1.2 (commit de5dc89)

## Objetivo e âmbito

Cobre as partes da aplicação, as fronteiras entre elas e onde ficam os dados. Não cobre o aspeto da interface, que está no [design](docs/design.md).

## Contexto

```mermaid
flowchart LR
    User[Pessoa que usa] -- abre, consulta e edita --> App[SQLite Workbench]
    App -- lê e escreve --> Db[(Ficheiro SQLite)]
    App -- lê e escreve --> Files[Ficheiros CSV e JSON]
    App -- guarda preferências --> Prefs[settings.json, history.json, favorites.json]
```

A pessoa usa a aplicação para abrir um ficheiro SQLite no seu computador. A aplicação lê e escreve esse ficheiro, importa e exporta CSV e JSON, e guarda as preferências, o histórico e os favoritos em ficheiros JSON. Não há rede nem servidor.

## Containers

| Container | Tecnologia | Responsabilidade |
| --- | --- | --- |
| Aplicação de _desktop_ | Rust, egui/eframe | interface, regras de interação e acesso aos dados |
| Base de dados | SQLite embutido (`rusqlite`, `bundled`) | os dados de quem usa; o ficheiro é escolhido por quem usa |
| Preferências | ficheiros JSON na pasta atual | língua, tema, linhas por página, histórico e favoritos |

## Responsabilidades e fronteiras

- O módulo `db` (`src/db/`) é o único que fala com o SQLite (`DatabaseManager`). Não depende do egui.
- `src/app/` é a aplicação: o estado, as ações, as operações em segundo plano e as preferências. Chama o `DatabaseManager`, recebe caminhos e devolve avisos como códigos (`Notice`).
- `src/ui/` é a interface: a estrutura `Gui`, que contém o `App`, desenha com o egui e reage ao utilizador. O `app`, o `db` e o `i18n` não a conhecem, e o `scripts/verificar.sh` confirma-o. Não usa o `rusqlite` diretamente.
- `src/i18n/` tem as línguas e os textos; não depende de nenhum outro módulo.
- As operações longas (carregar uma página, contar linhas, calcular estatísticas) correm numa thread própria, com uma ligação própria ao ficheiro, e devolvem o resultado por um `Arc<Mutex<Option<…>>>` que a interface consulta a cada frame.
- Os valores introduzidos por quem usa entram nas consultas como parâmetros; os nomes de tabelas e colunas são escapados.
- O SQL do separador «SQL» corre tal como foi escrito: é uma ferramenta para quem sabe o que faz.

## Fluxos principais

| Cenário | Onde |
| --- | --- |
| Carregar uma página de dados | `App::start_data_load` (`src/app/async_ops.rs`) → thread → `DatabaseManager::get_table_data` |
| Confirmar uma ação destrutiva | `App::ask` e `App::confirm` (`src/app/confirmations.rs`), desenhada por `show_destructive_confirm` (`src/ui/confirm.rs`) |

## Dados e persistência

- Os dados de quem usa ficam no ficheiro SQLite que escolheu; a aplicação não guarda cópias.
- As preferências, o histórico e os favoritos ficam em `settings.json`, `history.json` e `favorites.json`, na pasta atual. Mudá-los para as pastas do sistema está no [ROADMAP](ROADMAP.md).
- Não há migrações: a aplicação não tem esquema próprio.

## Segurança

- Não há rede, contas nem segredos.
- A fronteira de confiança é o ficheiro aberto: a aplicação executa o SQL que a pessoa escreve, com as permissões dela.
- As dependências passam pelo `cargo deny` na CI ([ADR 0001](docs/adr/0001-aceitar-excecoes-do-cargo-deny-vindas-do-egui.md)).

## Atributos de qualidade

| Atributo | Objetivo | Como se verifica |
| --- | --- | --- |
| Interface fluida | carregar dados sem bloquear a interface | operações longas em threads; <a confirmar: medição> |
| Portabilidade | um só executável para Windows e Linux | `release.yml` compila nos dois sistemas |
| Segurança dos dados | nenhuma ação destrutiva sem confirmação explícita | testes da confirmação (REQ-008) |

## Decisões

| ADR | Decisão | Estado |
| --- | --- | --- |
| [0001](docs/adr/0001-aceitar-excecoes-do-cargo-deny-vindas-do-egui.md) | aceitar as exceções do `cargo deny` que vêm do egui | aceite |
| [0002](docs/adr/0002-trabalhar-so-com-o-main-e-branches-temporarios.md) | trabalhar só com o `main` e branches temporários | aceite |
| [0003](docs/adr/0003-manter-a-aplicacao-num-so-crate.md) | manter a aplicação num só crate, sem camadas hexagonais | aceite |
| [0004](docs/adr/0004-manter-um-catalogo-proprio-de-textos.md) | manter um catálogo próprio de textos, com línguas em BCP 47 | aceite |
| [0005](docs/adr/0005-separar-o-codigo-em-db-i18n-app-e-ui.md) | separar o código em `db`, `i18n`, `app` e `ui` | aceite |
| [0006](docs/adr/0006-separar-backups-local-e-remoto.md) | separar o backup local (árvore no SSD) do remoto (snapshots cifrados no Drive) | aceite; a retirar (#55) |

## Riscos e questões em aberto

- Os ficheiros de preferências ficam na pasta atual, contra a convenção de onde guardar os ficheiros.

## Onde está no código

| Parte | Caminho |
| --- | --- |
| Arranque e janela | `src/main.rs` |
| Estado e ações | `src/app/` |
| Interface | `src/ui/` (um ficheiro por separador, janela e diálogo) |
| Acesso aos dados | `src/db/` |
| Textos da interface | `src/i18n/` |
| Ícone do Windows | `build.rs` |

Onde estão os testes e o que cobrem: [plano de testes](docs/test-plan.md).

