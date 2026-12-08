# Visão: SQLite Workbench

Uma aplicação _desktop_, para Windows e Linux, que permite abrir, consultar e editar bases de dados SQLite sem linha de comandos.

- Estado: rascunho
- Responsável: Carlos Canuto Costa

## Problema

Uma base de dados SQLite é um só ficheiro, fácil de partilhar, mas sem ferramentas não se consegue ver nem corrigir o conteúdo. A linha de comandos do `sqlite3` obriga a saber SQL de cor e não mostra os dados em tabela. As ferramentas gráficas que existem são, muitas vezes, pesadas, precisam de instalação ou só existem num sistema.

## Destinatários

| Quem | O que precisa |
| --- | --- |
| Quem desenvolve aplicações com SQLite | ver e corrigir os dados durante o desenvolvimento, experimentar consultas |
| Quem recebe uma base de dados para analisar | abrir o ficheiro, filtrar, ver estatísticas e exportar para CSV ou JSON |
| <a confirmar: outros perfis> | <a confirmar> |

## Objetivo

Abrir qualquer ficheiro SQLite com um programa portátil (um só executável, sem instalação) e fazer as tarefas comuns sem escrever SQL, mantendo o SQL disponível para o resto.

## Âmbito

- Abrir e criar bases de dados SQLite.
- Navegar, filtrar, ordenar e paginar os dados de uma tabela; inserir, editar e apagar registos.
- Ver o esquema, estatísticas por coluna e o diagrama de entidades e relações.
- Executar SQL, com histórico e favoritos.
- Importar CSV e exportar para CSV e JSON.
- Criar, renomear e apagar tabelas; compactar a base de dados.
- Interface em português e em inglês, com tema claro e escuro.

## Fora do âmbito

- Outros motores de bases de dados (PostgreSQL, MySQL): o projeto é só para SQLite.
- Acesso por rede ou multiutilizador: a aplicação abre ficheiros locais.
- Instalador (MSI, `.deb`, `.rpm`): por agora a aplicação é portátil; ver o [ROADMAP](../ROADMAP.md).

## Alternativas consideradas

| Alternativa | Porque não chega |
| --- | --- |
| Não fazer nada | continuar a depender da linha de comandos do `sqlite3` |
| Outras ferramentas verificadas | Com custo e com opções limitadas ou excessivas para o pretendido |

## Restrições

- Rust e egui, para um só executável em Windows e Linux.
- Licença EUPL-1.2; as dependências passam pela política do `cargo deny` ([ADR 0001](adr/0001-aceitar-excecoes-do-cargo-deny-vindas-do-egui.md)).
- Acessibilidade: WCAG 2.1 AA, na medida do que o egui permite (ver `guidelines/acessibilidade.md`).

## Riscos

| Risco | Efeito | Como reduzir |
| --- | --- | --- |
| Apagar dados por engano | perda de dados sem volta | confirmação explícita em todas as ações destrutivas (REQ-008) |
| O egui deixar de ser mantido ou mudar muito | trabalho para atualizar a interface | atualizar com regularidade; exceções do `cargo deny` revistas a cada atualização |
| Executável sem assinatura | aviso do SmartScreen no Windows | documentado no guia de instalação; assinatura no ROADMAP |

## Critérios de sucesso

- Uma pessoa abre uma base de dados, encontra um registo com o filtro e exporta o resultado para CSV sem ajuda.
- <a confirmar: outros critérios>
