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
| Barra lateral (250 px) | «Explorador DB»: ações rápidas, o ficheiro aberto, a pesquisa e a lista de tabelas | o botão direito numa tabela abre «Renomear» e «Apagar» |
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

As regras para usar a cor estão em [guidelines/user-interface.md](guidelines/user-interface.md) e em [guidelines/accessibility.md](guidelines/accessibility.md).

## Tipografia

- Família: as fontes por omissão do egui (proporcional e monoespaçada).
- Os tamanhos definem-se num só sítio, `src/app/style.rs`; o resto do código usa os estilos, sem tamanhos próprios.

| Estilo | Tamanho (pt) | Onde |
| --- | --- | --- |
| Título (`Heading`) | 20 | títulos, avisos das confirmações |
| Texto e botões (`Body`, `Button`) | 16 | quase toda a interface e o diagrama ER |
| Monoespaçada (`Monospace`) | 15 | editor SQL e esquema |
| Pequeno (`Small`) | 12 | rodapé e notas; é o mínimo |

- `Ctrl` + `+` e `Ctrl` + `-` ampliam e reduzem; o valor não fica guardado.

## Espaçamento e densidade

- Linhas das tabelas com 26 px e cabeçalho com 28 px: densas, para ver muitos registos.
- Os botões têm pelo menos 24 px de altura, e o ✏ de cada linha 24 × 24 px (WCAG 2.5.8).
- <a confirmar: os restantes alvos clicáveis, em especial as caixas de seleção>

## Componentes

### Botões

- As ações que precisam de uma base de dados aberta ficam desativadas até haver uma.

### Tabelas

- Um clique no cabeçalho ordena; outro inverte a ordem.
- O botão ✏ no início de cada linha abre «Editar» e «Apagar».

### Diálogos de confirmação

- Só confirmam com o botão de confirmar; Enter sem mudar o foco, Escape ou um clique fora cancelam.
- O que apaga dados mostra o aviso «Esta ação é irreversível» e o botão vermelho; «Compactar DB» pede confirmação sem eles.

## Interação

- As operações longas mostram progresso e não bloqueiam a interface.
- As mensagens de resultado aparecem como aviso temporário («Registo atualizado.», «Exportado!»).
- Ações destrutivas: claras, deliberadas e com confirmação.

## Estado da acessibilidade

O que esta interface já cumpre das [regras de acessibilidade](guidelines/accessibility.md).

- [ ] Contraste AA verificado em todos os pares, nos dois temas.
- [ ] Foco de teclado visível em todas as zonas interativas.
- [x] Estado nunca indicado só pela cor.
- [ ] Tudo alcançável por teclado. <a confirmar: menus de contexto e cabeçalhos da tabela>
- [x] Os dois temas mantêm a mesma hierarquia.

## Ligações

- Arquitetura: [ARCHITECTURE.md](../ARCHITECTURE.md)
- Regras: [interface](guidelines/user-interface.md) e [acessibilidade](guidelines/accessibility.md)
