# Roadmap

O que este projeto pretende implementar e em que estado está. Quando uma entrada começa, abre-se a issue (issue, branch e PR) e a entrada passa a «em curso», com a ligação à issue; quando o PR é integrado, passa a «feito», com a ligação ao PR, e fica aqui. O que mudou em cada versão está no [CHANGELOG](CHANGELOG.md).

Estados: `[ ]` planeado · `[~]` em curso (#issue) · `[x]` feito (#PR)

## Essencial

- [ ] **Executável de Windows sem o aviso do SmartScreen:** hoje, quem descarrega a aplicação vê «O Windows protegeu o computador» e tem de escolher «Executar mesmo assim», porque o executável não tem assinatura digital. Assinar o `.exe` no `release.yml` identifica o autor e protege contra ficheiros alterados. A escolha do serviço de assinatura (certificado de assinatura de código ou serviço na nuvem), o custo, a guarda da chave fora do repositório e o efeito real no SmartScreen decidem-se num ADR. Depois, o guia de instalação e o manual do utilizador deixam de mandar ignorar o aviso.

## Manutenção e segurança

- [x] **Resolver as vulnerabilidades do `cargo audit`** (#7): `rusqlite` 0.43, `serde_json`, `url`; sai o `syntect`, que não era usado.
- [x] **Verificar o projeto com o `scripts/verificar.sh`** (#9): fmt, Clippy, testes, `cargo deny`, segredos e fins de linha, na CI e localmente.
- [x] **Documentar o projeto como o `project-starter`** (#11): perfil Standard, com as diretrizes de código, testes, arquitetura e acessibilidade.
- [x] **Harmonizar com o `project-starter` e o `engineering-handbook`** (#23, #24, #25, #27): memória local em `.tmp/NOTES.md` e internacionalização (catálogo completo, códigos de erro, BCP 47).
- [x] **Atualizar e reduzir as dependências** (#33, #34, #35): `rusqlite` 0.44, `rfd` 0.18, `ico` 0.6 e `egui_extras` sem as funcionalidades por omissão.
- [ ] **Aplicar o que falta do `project-starter` e do `engineering-handbook`** (#26): os pontos que dependem de alterações ainda não integradas lá.
- [ ] **Rever as exceções do `cargo deny`:** quando o egui for atualizado, retirar as exceções do [ADR 0001](docs/adr/0001-aceitar-excecoes-do-cargo-deny-vindas-do-egui.md) que deixarem de ser precisas.
- [ ] **Separar o código em `db`, `i18n`, `app` e `ui` e dividir os ficheiros grandes** (#40): `dialogs_ui.rs`, `localization.rs`, `db.rs` e `dialogs.rs` passam das 400 linhas de referência da diretriz [coding.md](docs/guidelines/coding.md). Divide-se por assunto, só a mover código. Faz-se depois da versão 0.2.0.
- [x] **Atualizar o egui para a 0.38** (#37): não retira nenhum dos avisos de crates sem manutenção.

## Publicação

- [x] **Releases com testes, `.exe` solto e `SHA256SUMS.txt`** (#13): o `release.yml` corre os testes antes de compilar e publica os ficheiros com a arquitetura no nome (`windows-x64`, `linux-x64`).
- [x] **Versão 0.1.3** (#15): a primeira com as correções de segurança e a documentação.
- [x] **Versão 0.2.0** (#43): verificação de integridade, letra maior e dependências atualizadas.
- [ ] **Pacotes `.deb` e `.rpm`:** para instalar no Linux pelo gestor de pacotes.
- [ ] **macOS (ARM64):** compilar e publicar com o mesmo `release.yml`.

## Aplicação

- [ ] **Guardar as preferências nas pastas do sistema:** `settings.json`, `history.json` e `favorites.json` passam da pasta atual para a pasta de configuração e de dados do sistema (`%APPDATA%`, `~/.config`, `~/.local/share`), como pede a convenção «Onde guardar os ficheiros» do engineering-handbook. Precisa da transição para quem já os tem ao lado do executável e da avaliação da dependência `directories`.
- [ ] **Importar CSV com outros separadores:** hoje só se aceita `;`, e um ficheiro separado por vírgulas fica todo numa coluna. Detetar o separador ou deixar escolhê-lo.
- [ ] **Avisar logo que o CSV está vazio:** ao escolher o ficheiro, antes de pedir o nome da tabela.
- [x] **Aumentar o tamanho da letra** (#38): texto a 16 pt e nada abaixo de 12 pt.
- [x] **Verificar a integridade da base** (#41): `integrity_check` e `foreign_key_check` numa ação própria.
- [x] **Pedir confirmação antes de compactar** (#42): o `VACUUM` corre hoje sem perguntar.
- [ ] **Testes do `DatabaseManager`:** testes de integração do `src/db.rs` sobre uma base SQLite em memória, a começar pelos filtros e pelo escape de nomes.

## Por confirmar

- [ ] **Contraste das cores próprias da aplicação:** medir os pares do [design](docs/design.md#cor) nos dois temas (WCAG AA).
- [ ] **Arrastar no diagrama ER (WCAG 2.5.7):** as tabelas só se organizam a arrastar; confirmar se é essencial ou se precisa de uma alternativa com um clique ([regras](docs/guidelines/accessibility.md)).
- [ ] **Comportamento em tabelas `WITHOUT ROWID`:** a edição e o apagar de registos identificam as linhas pelo `rowid`.
- [ ] **Exportar com várias páginas:** confirmar se «Exportar» no separador «Dados» leva só a página atual ou todas.
