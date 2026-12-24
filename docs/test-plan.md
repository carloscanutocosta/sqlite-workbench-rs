# Plano de testes de SQLite Workbench

O que se testa neste projeto, onde, e o que fica de fora. As regras para escrever testes estão em [guidelines/test-writing.md](guidelines/test-writing.md); os comandos, no [guia de desenvolvimento](manuals/development/#testar).

## Riscos que os testes cobrem

| Risco | Consequência | Nível de teste |
| --- | --- | --- |
| Uma ação destrutiva corre sem confirmação explícita | perda de dados | unitário, com frames do egui simulados (REQ-008) |
| Um menu de contexto executa uma opção sem clique nela | ação não pedida | unitário, com frames do egui simulados (REQ-007) |
| Uma consulta do `DatabaseManager` devolve dados errados | dados errados mostrados ou gravados | integração com uma base em memória (só erros e filtro) |
| Um filtro ou nome de tabela quebra o SQL | erro ou injeção de SQL | integração (por fazer) |
| Uma dependência com aviso de segurança ou licença incompatível | risco para quem usa ou para a distribuição | `cargo deny`, na CI |

## Níveis de teste

| Nível | O que verifica | Ferramenta | Onde corre |
| --- | --- | --- | --- |
| Unitário | interação dos menus e diálogos, sem janela; frases, plurais e parâmetros do catálogo | `cargo test` | local e CI |
| Integração | `src/db.rs` sobre uma base SQLite em memória: erros e filtro | `cargo test` | local e CI; as restantes operações por fazer |
| Manual | os fluxos do [manual do utilizador](manuals/user/), os dois temas e as duas línguas | checklist abaixo | antes de cada versão |

## Onde estão os testes

| Ficheiro | O que cobre |
| --- | --- |
| `src/db_tests.rs` | os erros e o filtro do `DatabaseManager`, sobre uma base em memória |
| `src/localization_tests.rs` | paridade das línguas, plurais, parâmetros, BCP 47 e pseudolocalização |
| `src/app/error_text_tests.rs` | a frase de cada erro dos dados, nas duas línguas |
| `src/app/dialogs_ui.rs`, módulo `tests` | menus de contexto e confirmação, com frames do egui simulados, sem abrir janela |

## Ambientes

| Ambiente | Sistema | Para quê |
| --- | --- | --- |
| CI (`verificar.yml`) | Ubuntu | fmt, Clippy, testes, `cargo deny`, segredos, fins de linha |
| Release (`release.yml`) | Windows e Ubuntu | testes e compilação de release nos dois sistemas, em cada etiqueta `v*` e em cada PR que muda o `release.yml` |
| Manual | Windows 11 | os fluxos principais, antes de cada versão |

## Checklist manual antes de uma versão

- [ ] abrir uma base existente e criar uma nova
- [ ] paginar, ordenar e filtrar uma tabela
- [ ] inserir, editar e apagar um registo
- [ ] executar SQL com Ctrl+Enter; usar o histórico e os favoritos
- [ ] importar um CSV e exportar para CSV e JSON
- [ ] criar, renomear e apagar uma tabela; ver o diagrama ER
- [ ] mudar de tema e de língua, e reiniciar
- [ ] percorrer a interface com `SQLITE_WORKBENCH_PSEUDO=1`, à procura de texto fora do catálogo ou cortado

## Critérios para lançar uma versão

- [ ] o `./scripts/verificar.sh` passa na CI
- [ ] o `release.yml` testa e compila nos dois sistemas
- [ ] a checklist manual foi feita na versão a lançar

## Registo de resultados

A evidência fica em `docs/evidence/`, um ficheiro por verificação. Estados: `executed-passed`, `executed-failed`, `reviewed-only`, `not-run`, `not-applicable`. Só se escreve "testado" quando o teste foi executado.

## Fora do âmbito

- Testes de aspeto (capturas de ecrã): o egui desenha tudo, e as diferenças entre sistemas tornariam os testes frágeis.
- macOS: não há compilação nem testes para macOS.

## Limitações conhecidas

- Os testes do `src/db.rs` cobrem os erros e o filtro, não todas as operações.
- Em cada PR, os testes automáticos correm só em Linux; em Windows correm no `release.yml`, ao publicar uma versão, e no computador de quem desenvolve.
