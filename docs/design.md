# Design de SQLite Workbench

Uma interface de trabalho, densa e previsível, para ver e editar dados em tabela. Este documento diz **o que** a interface deve ser; a implementação está em `src/app/` e `src/dialogs.rs`.

- Revisto em: 2026-12-08, na versão v0.1.2
- Aplica-se a: GUI (egui), em Windows e Linux

## Visão geral

Para sessões de trabalho com bases de dados, curtas ou longas, num ecrã de computador. O mínimo da janela é 800 × 500 px; o tamanho inicial é 1100 × 700 px.

Otimizado para:

- ver muitos registos de uma vez, com alinhamento por colunas;
- chegar a qualquer tabela em dois cliques.

Deve transmitir:

- estrutura e calma: a tabela de dados é o centro.

Não deve transmitir:

- pressa nas ações destrutivas: apagar exige sempre um passo deliberado.

## Estrutura

| Zona | Contém | Regra |
| --- | --- | --- |
| Barra de menus | «Ficheiro», «Tabela», «Definições», «Acerca de» | todas as ações existem aqui, mesmo as que também têm botão |
| Barra lateral (210 px) | «Explorador DB»: ações rápidas, o ficheiro aberto, a pesquisa e a lista de tabelas | o botão direito numa tabela abre «Renomear» e «Apagar» |
| Conteúdo | a tabela selecionada, «Novo Registo», «Exportar» e os separadores «Dados», «Esquema», «Estatísticas» e «SQL» | ocupa todo o espaço restante |
| Rodapé | o autor | discreto; a versão está no título da janela |

## Tom visual

- Os temas por omissão do egui, escuro e claro, sem decoração própria.

## Cor

As cores são as dos temas do egui, com quatro exceções definidas no código. O contraste ainda não foi medido.

| Uso | Cor | Onde | Contraste verificado |
| --- | --- | --- | --- |
| aviso nas confirmações | `rgb(230, 160, 40)` | `src/app/dialogs_ui.rs` | <a confirmar, nos dois temas> |
| botão de ação destrutiva | fundo `rgb(180, 40, 40)` | `src/app/dialogs_ui.rs` | <a confirmar> |
| «Apagar» nos menus de contexto | `Color32::RED` | `src/app/dialogs_ui.rs` | <a confirmar, no tema claro> |
| cabeçalho das tabelas no diagrama ER | `rgb(31, 83, 141)` com texto claro | `src/dialogs.rs` | <a confirmar> |

Regras:

- Vermelho só para o que apaga dados.
- Uma cor nunca é o único sinal: «Apagar» tem sempre o texto, e as confirmações têm o aviso escrito.

## Tipografia

- Família: as fontes por omissão do egui (proporcional e monoespaçada).
- O editor SQL e o esquema usam a monoespaçada, 13 px.
- <a confirmar: tamanho mínimo do corpo de texto face aos 16 px recomendados>

## Espaçamento e densidade

- Linhas da tabela de dados com 22 px: densidade alta, para ver muitos registos.
- <a confirmar: alvos clicáveis de pelo menos 24 × 24 px (WCAG 2.5.8), em especial o botão ✏ de cada linha>

## Componentes

### Botões

- As ações que precisam de uma base de dados aberta ficam desativadas até haver uma.

### Tabelas

- Um clique no cabeçalho ordena; outro inverte a ordem.
- O botão ✏ no início de cada linha abre «Editar» e «Apagar».

### Diálogos de confirmação

- Mostram o aviso «Esta ação é irreversível» e só confirmam com o botão de confirmar; Enter sem mudar o foco, Escape ou um clique fora cancelam.

## Interação

- As operações longas mostram progresso e não bloqueiam a interface.
- As mensagens de resultado aparecem como aviso temporário («Registo atualizado.», «Exportado!»).
- Ações destrutivas: claras, deliberadas e com confirmação.

## Acessibilidade

- [ ] Contraste AA verificado em todos os pares, nos dois temas.
- [ ] Foco de teclado visível em todas as zonas interativas.
- [x] Estado nunca indicado só pela cor.
- [ ] Tudo alcançável por teclado. <a confirmar: menus de contexto e cabeçalhos da tabela>
- [x] Os dois temas mantêm a mesma hierarquia.

## Fazer e evitar

**Fazer:**

- pôr cada texto novo nas duas línguas, em `src/localization.rs`;
- confirmar qualquer ação nova que apague ou substitua dados.

**Evitar:**

- cores fixas que só funcionam num dos temas;
- diálogos encadeados.

## Intenções para agentes de IA

- Escolher os componentes do egui antes de desenhar à mão.
- Escolher a estrutura existente (menus, barra lateral, separadores) antes de zonas novas.

Em caso de dúvida: a tabela de dados é o centro, e nada se apaga sem confirmação.

## Ligações

- Arquitetura: [ARCHITECTURE.md](../ARCHITECTURE.md)
- Diretriz de acessibilidade: [guidelines/acessibilidade.md](guidelines/acessibilidade.md)
