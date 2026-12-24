# Requisitos: SQLite Workbench

Cada requisito tem um identificador estável (`REQ-NNN`) que nunca se reutiliza. Um requisito que deixa de valer fica com o estado `retirado`; não se apaga.

Os requisitos abaixo descrevem o que a versão 0.1.2 já faz. Quase todos ainda não têm testes automáticos: a coluna «Testes» diz o que existe, e o que falta está na [estratégia de testes](test-strategy.md).

## REQ-001 — Abrir e criar uma base de dados

- Estado: implementado
- Prioridade: tem de ter

**Necessidade.** Quem trabalha com SQLite precisa de abrir um ficheiro existente ou começar um novo.

**Comportamento.** «Ficheiro → Carregar .DB» abre um ficheiro `.db`, `.sqlite` ou `.sqlite3` (ou outro, com «All Files»). «Ficheiro → Nova DB» cria um ficheiro novo. A lista de tabelas aparece na barra lateral.

**Critérios de aceitação.**

- Dado um ficheiro SQLite válido, quando o abro, então vejo as tabelas na barra lateral e o nome do ficheiro.
- Dado um ficheiro que não é SQLite, quando o abro, então vejo uma mensagem de erro e a aplicação continua a funcionar.

**Restrições.** Nenhuma.

| Contrato | ADR | Testes | Evidência |
| --- | --- | --- | --- |
| — | — | — | — |

## REQ-002 — Consultar os dados de uma tabela

- Estado: implementado
- Prioridade: tem de ter

**Necessidade.** Ver os registos de uma tabela sem escrever SQL, mesmo em tabelas grandes.

**Comportamento.** O separador «Dados» mostra a tabela selecionada, por páginas (100, 500, 1000 ou 5000 linhas). Um clique no cabeçalho ordena pela coluna; um segundo clique inverte a ordem. O filtro escolhe a coluna («Todos» para todas), o operador e o valor. Os dados carregam-se sem bloquear a interface.

**Critérios de aceitação.**

- Dada uma tabela com mais linhas do que cabem numa página, quando uso «Próxima» e «Anterior», então vejo as páginas seguintes e o total de páginas.
- Dado um filtro, quando carrego em «Pesquisar» ou Enter, então só vejo as linhas que o cumprem; «Limpar» repõe todas.

**Restrições.** O valor do filtro entra na consulta como parâmetro, nunca concatenado no SQL.

| Contrato | ADR | Testes | Evidência |
| --- | --- | --- | --- |
| — | — | — | — |

## REQ-003 — Inserir, editar e apagar registos

- Estado: implementado
- Prioridade: tem de ter

**Necessidade.** Corrigir dados sem escrever `INSERT`, `UPDATE` ou `DELETE`.

**Comportamento.** «Novo Registo» abre um formulário com as colunas da tabela. O botão ✏ de cada linha abre um menu com «Editar» e «Apagar». Apagar pede confirmação (REQ-008).

**Critérios de aceitação.**

- Dado um registo, quando o edito e carrego em «Guardar», então vejo «Registo atualizado.» e o valor novo na tabela.
- Dado um valor que viola uma restrição da tabela, quando guardo, então vejo a mensagem de erro do SQLite e nada muda.

**Restrições.** Os registos identificam-se pelo `rowid`. <a confirmar: comportamento em tabelas `WITHOUT ROWID`>

| Contrato | ADR | Testes | Evidência |
| --- | --- | --- | --- |
| — | — | — | — |

## REQ-004 — Ver o esquema e as estatísticas

- Estado: implementado
- Prioridade: deve ter

**Necessidade.** Perceber a estrutura e o conteúdo de uma tabela antes de a usar.

**Comportamento.** O separador «Esquema» mostra o `CREATE TABLE`. O separador «Estatísticas» calcula, por coluna, os preenchidos, vazios, únicos, mínimo, máximo, média e valores mais frequentes, sem bloquear a interface, e permite guardá-las em JSON («Guardar JSON»).

**Critérios de aceitação.**

- Dada uma tabela, quando abro «Estatísticas», então vejo o progresso por coluna e depois os resultados.

**Restrições.** Nenhuma.

| Contrato | ADR | Testes | Evidência |
| --- | --- | --- | --- |
| — | — | — | — |

## REQ-005 — Executar SQL

- Estado: implementado
- Prioridade: tem de ter

**Necessidade.** Fazer o que a interface não cobre.

**Comportamento.** O separador «SQL» tem um editor com autocompletar de palavras-chave, tabelas e colunas. «Executar» ou Ctrl+Enter corre a consulta e mostra o resultado em tabela. As consultas ficam no «Histórico»; ★ junta a consulta aos «Favoritos». Um clique numa consulta do histórico ou dos favoritos copia-a para o editor.

**Critérios de aceitação.**

- Dada uma consulta `SELECT`, quando a executo, então vejo as colunas e as linhas do resultado.
- Dada uma consulta com erro, quando a executo, então vejo a mensagem do SQLite.

**Restrições.** O SQL corre com as permissões de quem usa a aplicação, sem restrições.

| Contrato | ADR | Testes | Evidência |
| --- | --- | --- | --- |
| — | — | — | — |

## REQ-006 — Importar e exportar

- Estado: implementado
- Prioridade: deve ter

**Necessidade.** Trazer dados de folhas de cálculo e levar resultados para outras ferramentas.

**Comportamento.** «Importar CSV» cria uma tabela nova a partir de um ficheiro CSV. «Exportar» guarda os dados do separador atual («Dados» ou «SQL») em CSV ou JSON.

**Critérios de aceitação.**

- Dado um CSV com cabeçalho, quando o importo, então aparece uma tabela nova com essas colunas e as linhas do ficheiro.
- Dado o separador «Dados» com um filtro, quando exporto, então o ficheiro tem as linhas visíveis. <a confirmar: só a página atual ou todas as páginas>

**Restrições.** Nenhuma.

| Contrato | ADR | Testes | Evidência |
| --- | --- | --- | --- |
| — | — | — | — |

## REQ-007 — Gerir tabelas e a base de dados

- Estado: implementado
- Prioridade: deve ter

**Necessidade.** Mudar a estrutura sem escrever `CREATE`, `ALTER` ou `DROP`.

**Comportamento.** «Tabela → Nova Tabela» abre um diálogo com colunas (nome, tipo, PK, NN, AI) e chaves estrangeiras. O botão direito numa tabela da barra lateral abre «Renomear» e «Apagar». «Ficheiro → Compactar DB» corre o `VACUUM`. «Tabela → Diagrama ER» mostra as tabelas e as chaves estrangeiras; as caixas podem ser arrastadas.

**Critérios de aceitação.**

- Dado o menu de contexto aberto, quando clico fora dele ou com o botão direito noutro sítio, então o menu fecha sem executar nada.
- Dado o menu de contexto aberto, quando clico numa opção, então a opção é executada.

**Restrições.** Nenhuma.

| Contrato | ADR | Testes | Evidência |
| --- | --- | --- | --- |
| — | — | `click_outside_over_central_panel_dismisses`, `right_click_outside_dismisses`, `opening_click_does_not_dismiss`, `click_on_menu_item_is_delivered_and_does_not_dismiss`, `no_click_does_not_dismiss` | — |

## REQ-008 — Confirmar as ações destrutivas

- Estado: implementado
- Prioridade: tem de ter

**Necessidade.** Não perder dados por um clique ou uma tecla por engano.

**Comportamento.** Apagar um registo, apagar uma tabela e compactar a base de dados pedem confirmação, com o aviso de que a ação é irreversível. Só confirma quem carrega explicitamente no botão de confirmar.

**Critérios de aceitação.**

- Dada a confirmação aberta, quando carrego em Enter sem mudar o foco, em Escape ou clico fora, então a ação é cancelada.
- Dada a confirmação aberta, quando não faço nada, então ela continua aberta.

**Restrições.** Nenhuma.

| Contrato | ADR | Testes | Evidência |
| --- | --- | --- | --- |
| — | — | `confirm_stays_open_without_input`, `enter_without_moving_focus_cancels`, `escape_cancels`, `click_outside_cancels`, `only_explicitly_reaching_the_confirm_button_confirms` | — |

## REQ-009 — Língua, tema e preferências

- Estado: implementado
- Prioridade: deve ter

**Necessidade.** Usar a aplicação na língua e com o contraste que cada pessoa prefere.

**Comportamento.** «Definições» escolhe a língua (português ou inglês), o tema (escuro ou claro) e as linhas por página. As preferências, o histórico e os favoritos guardam-se entre sessões (ver a [referência](manuals/reference/)). A língua nova aplica-se logo; a língua de recurso é o português europeu (`pt-PT`).

**Critérios de aceitação.**

- Dado o tema claro escolhido, quando reinicio a aplicação, então ela abre com o tema claro.

**Restrições.** Nenhuma.

| Contrato | ADR | Testes | Evidência |
| --- | --- | --- | --- |
| — | — | — | — |
