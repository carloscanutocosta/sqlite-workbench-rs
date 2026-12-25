# Referência de SQLite Workbench

A configuração, os ficheiros e os formatos, tal como estão na versão atual. Para aprender a usar o programa, vê o manual do utilizador (`../user/`). As mudanças entre versões estão no CHANGELOG.

- Versão: v0.2.1 · Revisto em: 2026-12-25

A aplicação não tem comandos, opções de linha de comandos nem variáveis de ambiente: tudo se faz na janela.

## Configuração

As preferências guardam-se em `settings.json`, sempre que mudam em «Definições».

| Chave | Tipo | Valores | Valor por omissão | Efeito |
| --- | --- | --- | --- | --- |
| `language` | texto | `"pt-PT"`, `"en-GB"` | `"pt-PT"` | língua da interface |
| `theme` | texto | `"Dark"`, `"Light"` | `"Dark"` | tema escuro ou claro |
| `rows_per_page` | número | `100`, `500`, `1000`, `5000` | `1000` | linhas por página no separador «Dados» |

Se o ficheiro não existir ou não for válido, a aplicação usa os valores por omissão.

A língua é reconhecida pela primeira parte do código (BCP 47), sem ligar a maiúsculas nem à região: `en-US` conta como inglês. Os valores `"Pt"` e `"En"`, das versões até à 0.1.3, continuam a ser lidos. Uma língua que a aplicação não tem dá `pt-PT`, a língua de recurso, sem alterar as outras preferências.

## Pastas e ficheiros

Os três ficheiros ficam na **pasta atual** da aplicação: ao abrir o executável com duplo clique, é a pasta do executável; com `cargo run`, é a pasta do projeto.

| Ficheiro | Para quê | Quem escreve |
| --- | --- | --- |
| `settings.json` | as preferências (tabela acima) | a aplicação, quando mudam |
| `history.json` | as últimas 20 consultas executadas no separador «SQL», a mais recente primeiro | a aplicação, a cada consulta |
| `favorites.json` | as consultas marcadas com ★ | a aplicação, a cada favorito |

Para levar as preferências para outro computador, copia os três ficheiros para a pasta do executável.

## Formatos

| Operação | Formato | Notas |
| --- | --- | --- |
| Abrir e criar | SQLite 3 (`.db`, `.sqlite`, `.sqlite3`) | o SQLite vem embutido na aplicação |
| Importar | CSV, com cabeçalho | cria uma tabela nova com as colunas do cabeçalho. Separador `;` e codificação UTF-8 |
| Exportar dados | CSV ou JSON | o separador «Dados» ou o resultado do «SQL»; o CSV usa `;`. <a confirmar: estrutura do JSON> |
| Exportar estatísticas | JSON | «Guardar JSON» no separador «Estatísticas» |

## Atalhos de teclado

| Atalho | Onde | O que faz |
| --- | --- | --- |
| `Ctrl+Enter` | editor SQL | executa a consulta |
| `Enter` | campo de pesquisa do separador «Dados» | aplica o filtro |
| `Escape` | confirmação | cancela |
| `Ctrl` + `+` e `Ctrl` + `-` | em toda a janela | amplia e reduz; o valor não fica guardado |
