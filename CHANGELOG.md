# Changelog

As alterações deste projeto, da mais recente para a mais antiga. O formato segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/), e as versões seguem o [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [Não publicado]

### Mudado

- O backup passa a manter uma árvore navegável no SSD externo e snapshots cifrados no Google Drive; inclui ficheiros locais e `.tmp/`, exclui as pastas regeneráveis (como `target/`, `dist/`, `node_modules/` e `venv/`) e não apaga backups automaticamente. O restauro pode preparar ficheiros do SSD ou de um snapshot do Drive sem alterar o repositório atual (#53).

## [0.2.1] — 2026-12-25

### Mudado

- A janela «Acerca» mostra a organização como Normordis e, no lugar de «Todos os direitos reservados», a licença EUPL-1.2.
- A janela de inserir ou editar um registo mostra no título o nome da tabela.

### Corrigido

- Gravar um registo depois de escolher outra tabela, com a janela aberta, escrevia na tabela escolhida depois; agora escreve sempre na tabela onde a janela foi aberta (#40).
- Abrir ou criar uma base de dados fecha as janelas de registo, de criar tabela e de pedir um nome, que eram da base anterior (#40).

## [0.2.0] — 2026-12-25

### Acrescentado

- «Verificar integridade», em «Ficheiro» e na barra lateral: procura corrupção e chaves estrangeiras partidas, sem alterar a base (#18).

### Mudado

- O SQLite embutido passa da versão 3.54.1 para a 3.55.0, com correções de erros (#32).
- A letra é maior em toda a aplicação: o texto passa de 13 para 16 pt e o mais pequeno de 9 para 12 pt. As linhas das tabelas e a barra lateral crescem com ela (#22).
- A interface usa o egui 0.38: muda ligeiramente o aspeto das tabelas e da janela «Acerca» (#32).
- Os pacotes das Releases levam só a licença em inglês. As outras versões da EUPL, com igual valor, estão na [página oficial](https://interoperable-europe.ec.europa.eu/collection/eupl/eupl-text-eupl-12).
- A interface fica toda na língua escolhida, incluindo temas, janelas de ficheiros e mensagens de erro, com plurais certos e vírgula decimal em português. O detalhe devolvido pelo SQLite ou pelo leitor de CSV continua em inglês (#21).
- A língua guarda-se como `pt-PT` ou `en-GB`, e a preferência já guardada mantém-se. Quem voltar a uma versão anterior repõe a língua, o tema e as linhas por página (#21).

### Corrigido

- «Compactar DB» pede confirmação antes de reescrever o ficheiro (#39).
- Filtrar por uma coluna chamada `All` ou `Todos` pesquisava em todas as colunas (#21).
- Uma língua desconhecida em `settings.json` fazia perder também o tema e as linhas por página (#21).
- O aviso de exportação das estatísticas passa a dizer para onde o ficheiro foi (#21).

## [0.1.3] — 2026-12-08

### Acrescentado

- Guia de instalação e manual do utilizador, em `docs/` (#10).
- As Releases publicam também o executável de Windows à parte e um `SHA256SUMS.txt` para confirmar os ficheiros descarregados (#12).

### Mudado

- Os ficheiros das Releases têm a arquitetura no nome: `windows-x64` e `linux-x64` (#12).

### Corrigido

- Vulnerabilidades em dependências, entre elas uma no SQLite embutido: `rusqlite` 0.43 (SQLite corrigido), `serde_json` 1.0.157 e `url` 2.5.9 (#7).

## [0.1.2] — 2026-11-08

### Acrescentado

- «Ficheiro → Nova DB», para criar uma base de dados.
- Pacotes para Windows (ZIP) e Linux (TAR.GZ) publicados nas Releases do GitHub (#4).

### Mudado

- egui e eframe atualizados para a 0.37 (#1).
- O executável de Windows abre sem janela de consola (#4).

### Corrigido

- As ações destrutivas pedem confirmação explícita, e os menus de contexto fecham com um clique fora (#1).
- O tema da tabela de dados segue o tema escolhido (#2).
- O botão «Fechar» da janela «Acerca de» não fazia nada.
- Vulnerabilidades em dependências (#1).

## [0.1.1] — 2026-04-18

### Acrescentado

- Janela «Acerca de».
- Menus da barra superior em português.

### Corrigido

- Os menus de contexto seguiam o ponteiro em vez de ficarem no sítio.
- O fundo da grelha ignorava o tema claro.
- O botão «Cancelar» dos diálogos de inserir e editar registos não fazia nada.

## [0.1.0] — 2026-04-18

### Acrescentado

- Primeira versão: abrir bases de dados SQLite, consultar, filtrar e editar dados, esquema, estatísticas, editor SQL com histórico e favoritos, importar CSV, exportar CSV e JSON, criar, renomear e apagar tabelas, diagrama ER, compactar, tema claro e escuro, interface em português e em inglês.

[Não publicado]: https://github.com/carloscanutocosta/sqlite-workbench-rs/compare/v0.2.1...HEAD
[0.2.1]: https://github.com/carloscanutocosta/sqlite-workbench-rs/releases/tag/v0.2.1
[0.2.0]: https://github.com/carloscanutocosta/sqlite-workbench-rs/releases/tag/v0.2.0
[0.1.3]: https://github.com/carloscanutocosta/sqlite-workbench-rs/releases/tag/v0.1.3
[0.1.2]: https://github.com/carloscanutocosta/sqlite-workbench-rs/releases/tag/v0.1.2
