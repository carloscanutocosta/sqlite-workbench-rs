# Contribuir para SQLite Workbench

Correções, testes, traduções e melhorias à documentação são bem-vindos. Funcionalidades novas devem caber na [visão](docs/vision.md).

## Antes de começar

- Para correções pequenas, abre diretamente um pull request.
- Para funcionalidades novas, ou mudanças de API ou de formato, abre primeiro uma issue com o problema e a proposta.
- Vê na [arquitetura](ARCHITECTURE.md) como o projeto está feito.
- Lê as [diretrizes do projeto](docs/guidelines/README.md) da área em que vais mexer.
- Para preparar o ambiente, segue o [guia de desenvolvimento](docs/manuals/development/).

## Língua

- Documentação em português de Portugal. O [README.md](README.md), na raiz, é em inglês; as versões em [português](docs/i18n/README.pt-PT.md) e em [francês](docs/i18n/README.fr.md) estão em `docs/i18n/` e mudam no mesmo PR.
- Mensagens de commit, títulos de PR e nomes no código em inglês. Os commits anteriores a dezembro de 2026 estão em português e ficam como estão.
- A interface da aplicação existe em português e em inglês: um texto novo entra nas duas línguas, em `src/i18n/` (`pt.rs` e `en.rs`, com a chave em `mod.rs`), como frase completa com parâmetros nomeados (`{table}`).

## Roadmap e ficheiros locais

- O [ROADMAP.md](ROADMAP.md) diz o que o projeto prevê implementar e o estado de cada entrada: `[ ]` planeado, `[~]` em curso (com a issue), `[x]` feito (com o PR). Uma ideia nova entra por PR no roadmap; quando começa, abre-se a issue.
- `.tmp/` guarda ficheiros temporários (textos de commit e de PR, planos) e a memória local do projeto, em `.tmp/NOTES.md`. As bases de dados de teste locais e o que os testes geram, como PDF e outros documentos, ficam em `.tmp/test/`.
- O `.tmp/` está no `.gitignore`: nunca é versionado. O que tiver de ser partilhado vai para o roadmap ou para uma issue.
- **Limpa o `.tmp/` à medida:** apaga o que criaste logo que deixe de ser preciso: o texto de uma issue, de um commit ou de um PR, depois de usado; um plano, depois de o PR ser integrado (antes, passa as decisões para um ADR e as lições para onde couberem). Ficam a memória (`.tmp/NOTES.md`), a pasta de testes (`.tmp/test/`), os modelos (`_modelo.md`) e os registos que se acumulam (`metricas.csv`).

## Branches e commits

- O `main` é o único branch permanente ([ADR 0002](docs/adr/0002-trabalhar-so-com-o-main-e-branches-temporarios.md)).
- Um branch por issue, a partir do `main` atualizado: `<tipo>/<issue>-<descrição-curta>`, por exemplo `docs/12-guia-instalacao`. O branch apaga-se depois do merge, no GitHub e localmente.
- Commits por intenção, em [Conventional Commits](https://www.conventionalcommits.org/): `type(scope): summary`.
- Os testes e a documentação da alteração vão no mesmo commit. Exceção: no ciclo com testes congelados (TDD), os testes de aceitação entram antes, num commit `test:` próprio, a falhar pela razão certa, e o código vem nos commits seguintes do mesmo PR.

## Validar

Antes de propor uma alteração, corre:

```bash
./scripts/verificar.sh
```

A CI corre o mesmo comando; um pull request só entra com a CI verde. Em Windows, corre-o no Git Bash.

Para correres a versão rápida (sem os testes) antes de cada commit, ativa os hooks do repositório uma vez por clone, apontando `core.hooksPath` para `.githooks`.

## Definição de pronto

Uma alteração só está pronta quando:

- [ ] os testes cobrem o comportamento novo, e o `./scripts/verificar.sh` passa;
- [ ] a documentação descreve o estado novo: o README e os manuais afetados;
- [ ] o [CHANGELOG.md](CHANGELOG.md) tem a entrada em `## [Não publicado]`, com a ligação à issue ou ao PR. Uma alteração sem efeito para quem usa (refatoração, CI, testes) não tem entrada, e o PR diz porquê;
- [ ] a entrada do [ROADMAP.md](ROADMAP.md), se existir, tem o estado certo.

## Versões

- As versões seguem o [Versionamento Semântico](https://semver.org/lang/pt-BR/): MAJOR quando quem usa tem de se adaptar, MINOR para funcionalidades novas e PATCH para correções.
- Fechar uma versão é um PR próprio, `chore(release): X.Y.Z`, que:
  - passa `[Não publicado]` a `[X.Y.Z] — AAAA-MM-DD` no CHANGELOG e atualiza as ligações no fundo;
  - sobe a versão no `Cargo.toml` e no `Cargo.lock` (o `release.yml` recusa uma etiqueta diferente);
  - revê os manuais e atualiza a «Versão» e a data no topo do manual do utilizador e da referência;
  - acrescenta a versão ao ROADMAP.
- Depois de integrado e com a CI do `main` verde, o responsável põe a etiqueta anotada `vX.Y.Z` nesse commit e publica-a. **O `push` da etiqueta publica logo a release**, com os executáveis e o `SHA256SUMS.txt`. Uma etiqueta publicada não se move nem se apaga: um erro corrige-se com uma versão nova.
- No fim, trocam-se as notas automáticas da release pela secção da versão no CHANGELOG.

## Pull requests

- Um assunto por PR, de preferência pequeno.
- Preenche o modelo: o quê, porquê e como testaste.
- Distingue o que executaste do que só reviste.
- A descrição termina com `Closes #NN`.
- O merge faz-se com **Create a merge commit**, para manter os commits do branch tal como foram revistos.

## Ferramentas, incluindo IA

Usa as ferramentas e os métodos que quiseres, incluindo assistentes de IA. O que se avalia é a contribuição: tem de cumprir as diretrizes e passar na verificação. Respondes pelo que submetes: tens de compreender a alteração e conseguir explicá-la na revisão.

## Segurança

Não abras issues públicas para vulnerabilidades. Segue o [SECURITY.md](SECURITY.md).

## Licença

Ao contribuir, aceitas que a tua contribuição é distribuída sob a licença do projeto: [EUPL-1.2](LICENSE).
