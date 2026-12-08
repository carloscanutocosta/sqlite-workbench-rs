# Manual do utilizador de SQLite Workbench

Para quem quer abrir, consultar e editar bases de dados SQLite sem linha de comandos. Os nomes dos menus e botões são os da interface em português.

- Versão: v0.1.3 · Revisto em: 2026-12-08

A instalação está no [guia de instalação](../../guia-de-instalacao.md). As preferências e os ficheiros exatos estão na referência (`../reference/`).

## Capítulos

| Capítulo | O que aprendes |
| --- | --- |
| [Abrir ou criar uma base de dados](01-abrir-ou-criar-uma-base-de-dados.md) | começar a trabalhar com um ficheiro |
| [Consultar dados](02-consultar-dados.md) | navegar, ordenar, filtrar e paginar |
| [Editar registos](03-editar-registos.md) | inserir, alterar e apagar |
| [Executar SQL](04-executar-sql.md) | consultas, histórico e favoritos |
| [Importar e exportar](05-importar-e-exportar.md) | CSV e JSON |
| [Gerir tabelas](06-gerir-tabelas.md) | criar, renomear, apagar, compactar e ver o diagrama ER |
| [Ver estatísticas](07-ver-estatisticas.md) | resumo de cada coluna |

## Primeiro acesso

Abre o executável. A janela mostra:

- em cima, os menus «Ficheiro», «Tabela», «Definições» e «Acerca de»;
- à esquerda, o «Explorador DB», com as ações rápidas e a lista de tabelas;
- ao centro, «Nenhum ficheiro carregado.», até abrires uma base de dados.

Em «Definições» escolhes a língua (português ou inglês), o tema (escuro ou claro) e as linhas por página. A língua nova aplica-se depois de reiniciar a aplicação.

## Acessibilidade

- Tema claro e tema escuro, em «Definições».
- Atalhos: `Ctrl+Enter` executa o SQL; `Enter` aplica o filtro; `Escape` cancela uma confirmação.
- Limitações conhecidas: o contraste das cores próprias da aplicação ainda não foi medido, e nem tudo é alcançável só por teclado (ver o [design](../../design.md#acessibilidade)).

## Perguntas frequentes

**Onde ficam as minhas preferências e o histórico?** Em `settings.json`, `history.json` e `favorites.json`, na pasta do executável. Ver a referência (`../reference/`).

**O Windows mostra um aviso do SmartScreen ao abrir.** O executável não tem assinatura digital. Em «Mais informações», escolhe «Executar mesmo assim».

**Posso desfazer um registo apagado?** Não. Por isso a aplicação pede sempre confirmação. Faz uma cópia do ficheiro antes de mudanças grandes.

## Obter ajuda

Abre uma [issue](https://github.com/carloscanutocosta/sqlite-workbench-rs/issues/new/choose) com a versão (no título da janela), o sistema, o que fizeste e a mensagem de erro. Não incluas dados pessoais nem a base de dados, se tiver dados reais.
