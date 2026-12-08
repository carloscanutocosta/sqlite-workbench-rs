# Referência de SQLite Workbench

A configuração, os ficheiros e os formatos, tal como estão na versão atual. Para aprender a usar o programa, vê o manual do utilizador (`../user/`). As mudanças entre versões estão no CHANGELOG.

- Versão: v0.1.2 · Revisto em: 2026-12-08

A aplicação não tem comandos, opções de linha de comandos nem variáveis de ambiente: tudo se faz na janela.

## Configuração

As preferências guardam-se em `settings.json`, sempre que mudam em «Definições».

| Chave | Tipo | Valores | Valor por omissão | Efeito |
| --- | --- | --- | --- | --- |
| `language` | texto | `"Pt"`, `"En"` | `"Pt"` | língua da interface; aplica-se depois de reiniciar |
| `theme` | texto | `"Dark"`, `"Light"` | `"Dark"` | tema escuro ou claro |
| `rows_per_page` | número | `100`, `500`, `1000`, `5000` | `1000` | linhas por página no separador «Dados» |

Se o ficheiro não existir ou não for válido, a aplicação usa os valores por omissão.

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
| Importar | CSV, com cabeçalho | cria uma tabela nova com as colunas do cabeçalho. <a confirmar: separador e codificação aceites> |
| Exportar dados | CSV ou JSON | o separador «Dados» ou o resultado do «SQL». <a confirmar: estrutura do JSON> |
| Exportar estatísticas | JSON | «Guardar JSON» no separador «Estatísticas» |

## Atalhos de teclado

| Atalho | Onde | O que faz |
| --- | --- | --- |
| `Ctrl+Enter` | editor SQL | executa a consulta |
| `Enter` | campo de pesquisa do separador «Dados» | aplica o filtro |
| `Escape` | confirmação de uma ação destrutiva | cancela |
