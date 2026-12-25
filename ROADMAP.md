# Roadmap

O que este projeto pretende implementar e em que estado está. Quando uma entrada começa, abre-se a issue (issue, branch e PR) e a entrada passa a «em curso», com a ligação à issue; quando o PR é integrado, passa a «feito», com a ligação ao PR, e fica aqui. O que mudou em cada versão está no [CHANGELOG](CHANGELOG.md).

Estados: `[ ]` planeado · `[~]` em curso (#issue) · `[x]` feito (#PR)

As entradas estão agrupadas por assunto; o estado é de cada subentrada.

## Essencial

- [ ] **Executável de Windows sem o aviso do SmartScreen:** hoje, quem descarrega a aplicação vê «O Windows protegeu o computador» e tem de escolher «Executar mesmo assim», porque o executável não tem assinatura digital. Assinar o `.exe` no `release.yml` identifica o autor e protege contra ficheiros alterados. A escolha do serviço de assinatura (certificado de assinatura de código ou serviço na nuvem), o custo, a guarda da chave fora do repositório e o efeito real no SmartScreen decidem-se num ADR. Depois, o guia de instalação e o manual do utilizador deixam de mandar ignorar o aviso.

## Segurança

- **Ficheiros que não são de confiança**
  - [ ] **Endurecer a abertura de ficheiros que não são de confiança:** `trusted_schema=OFF`, `SQLITE_DBCONFIG_DEFENSIVE` e `cell_size_check=ON` em `DatabaseManager::open`, como [recomenda o SQLite](https://www.sqlite.org/security.html). Confirmar que as bases legítimas continuam a funcionar, incluindo pesquisa de texto (FTS5) com triggers.
  - [ ] **Abrir só para leitura:** uma opção, ao lado da abertura normal, para inspecionar um ficheiro sem risco de o alterar (de origem duvidosa ou numa pasta sincronizada). O modo fica visível enquanto a base está aberta e desativa as ações que alteram dados.
  - [ ] **Avisar sobre fórmulas no CSV exportado:** um valor começado por `=`, `+`, `-` ou `@` pode correr como fórmula numa folha de cálculo. Só o aviso no manual; os dados exportados não mudam.
- **Dependências**
  - [x] **Resolver as vulnerabilidades do `cargo audit`** (#7): `rusqlite` 0.43, `serde_json`, `url`; sai o `syntect`, que não era usado.
  - [x] **Atualizar e reduzir as dependências** (#33, #34, #35): `rusqlite` 0.44, `rfd` 0.18, `ico` 0.6 e `egui_extras` sem as funcionalidades por omissão.
  - [x] **Atualizar o egui para a 0.38** (#37): não retira nenhum dos avisos de crates sem manutenção.
  - [ ] **Rever as exceções do `cargo deny`:** a cada atualização do egui, retirar as exceções do [ADR 0001](docs/adr/0001-aceitar-excecoes-do-cargo-deny-vindas-do-egui.md) que deixarem de ser precisas. Na 0.38 continuam todas a ser precisas.

## Aplicação

- **CSV e exportação**
  - [ ] **Importar CSV com outros separadores:** hoje só se aceita `;`, e um ficheiro separado por vírgulas fica todo numa coluna. Detetar o separador ou deixar escolhê-lo.
  - [ ] **Avisar logo que o CSV está vazio:** ao escolher o ficheiro, antes de pedir o nome da tabela.
  - [ ] **Exportar com várias páginas:** confirmar se «Exportar» no separador «Dados» leva só a página atual ou todas.
- **Dados e base de dados**
  - [x] **Verificar a integridade da base** (#41): `integrity_check` e `foreign_key_check` numa ação própria.
  - [x] **Pedir confirmação antes de compactar** (#42): o `VACUUM` corria sem perguntar.
  - [ ] **Comportamento em tabelas `WITHOUT ROWID`:** a edição e o apagar de registos identificam as linhas pelo `rowid`.
- **Interface e acessibilidade**
  - [x] **Aumentar o tamanho da letra** (#38): texto a 16 pt e nada abaixo de 12 pt.
  - [ ] **Contraste das cores próprias da aplicação:** medir os pares do [design](docs/design.md#cor) nos dois temas (WCAG AA).
  - [ ] **Arrastar no diagrama ER (WCAG 2.5.7):** as tabelas só se organizam a arrastar; confirmar se é essencial ou se precisa de uma alternativa com um clique ([regras](docs/guidelines/accessibility.md)).
- **Preferências**
  - [ ] **Guardar as preferências nas pastas do sistema:** `settings.json`, `history.json` e `favorites.json` passam da pasta atual para a pasta de configuração e de dados do sistema (`%APPDATA%`, `~/.config`, `~/.local/share`), como pede a convenção «Onde guardar os ficheiros» do engineering-handbook. Precisa da transição para quem já os tem ao lado do executável e da avaliação da dependência `directories`.

## Código e documentação

- **Estrutura e testes**
  - [x] **Separar o código em `db`, `i18n`, `app` e `ui` e dividir os ficheiros grandes** (#46, #48, #49, #50): `dialogs_ui.rs`, `localization.rs`, `db.rs` e `dialogs.rs` passavam das 400 linhas de referência da diretriz [coding.md](docs/guidelines/coding.md). Divididos por assunto, e a lógica separada do desenho: o `app` não depende de nenhuma interface.
  - [ ] **Arquitetura hexagonal completa, como bancada de aprendizagem:** o projeto é pequeno o suficiente para aprender e treinar o padrão inteiro. Depois da #40, só o lado da interface está isolado; falta o `app` definir em `trait`s (portas) o que precisa dos dados e dos ficheiros, com o `db` e o sistema de ficheiros como adaptadores que os implementam. Faz-se por passos pequenos, cada um com o porquê explicado no PR, depois de um ADR que reveja o [0003](docs/adr/0003-manter-a-aplicacao-num-so-crate.md).
  - [ ] **Uma crate por interface, num workspace:** hoje há uma só interface, em `src/ui/`, e a separação entre pastas depende de disciplina e de verificações. Quando chegar a segunda interface (por exemplo, `iced` ou Qt), passa a haver uma crate com `db`, `app` e `i18n` e uma crate por interface: o compilador impõe a fronteira e cada binário leva só as suas dependências. Exige tornar pública a API do `app`, preparada pela #40, e um ADR que substitua o [0003](docs/adr/0003-manter-a-aplicacao-num-so-crate.md). Não se faz antes, para não antecipar.
  - [ ] **Experimentar o renderer `glow` (OpenGL) ao lado do `wgpu`:** não é outra interface, é outra forma de o `egui` desenhar, com a mesma `src/ui/`; não depende da #40 nem do workspace. Compilar uma variante com `glow` e comparar o arranque e a fluidez numa VM Linux em VMware e em hardware antigo (Surface Go 1). O `wgpu` mantém-se enquanto a comparação não justificar mudar (ver #32).
  - [ ] **Testes do `DatabaseManager`:** testes de integração do `src/db/` sobre uma base SQLite em memória, a começar pelos filtros e pelo escape de nomes.
  - [x] **Verificar o projeto com o `scripts/verificar.sh`** (#9): fmt, Clippy, testes, `cargo deny`, segredos e fins de linha, na CI e localmente.
- **Normas e documentação**
  - [x] **Documentar o projeto como o `project-starter`** (#11): perfil Standard, com as diretrizes de código, testes, arquitetura e acessibilidade.
  - [x] **Harmonizar com o `project-starter` e o `engineering-handbook`** (#23, #24, #25, #27): memória local em `.tmp/NOTES.md` e internacionalização (catálogo completo, códigos de erro, BCP 47).
  - [ ] **Aplicar o que falta do `project-starter` e do `engineering-handbook`** (#26): os pontos que dependem de alterações ainda não integradas lá.

## Publicação

- **Versões**
  - [x] **Releases com testes, `.exe` solto e `SHA256SUMS.txt`** (#13): o `release.yml` corre os testes antes de compilar e publica os ficheiros com a arquitetura no nome (`windows-x64`, `linux-x64`).
  - [x] **Versão 0.1.3** (#15): a primeira com as correções de segurança e a documentação.
  - [x] **Versão 0.2.0** (#43): verificação de integridade, letra maior e dependências atualizadas.
  - [x] **Versão 0.2.1** (#51): corrige o registo gravado na tabela errada.
- **Plataformas e pacotes**
  - [ ] **Pacotes `.deb` e `.rpm`:** para instalar no Linux pelo gestor de pacotes.
  - [ ] **macOS (ARM64):** compilar e publicar com o mesmo `release.yml`.
