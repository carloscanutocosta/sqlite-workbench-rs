# Gerir tabelas

**Antes de começar:** uma base de dados aberta. Apagar uma tabela não se desfaz: faz uma cópia do ficheiro antes.

## Criar uma tabela

1. Abre «Tabela → Nova Tabela», ou carrega em «Nova Tabela» na barra lateral.
2. Escreve o nome da tabela.
3. Em «Colunas», carrega em «+ Coluna» para cada coluna e preenche o «Nome» e o «Tipo». Marca «PK» (chave primária), «NN» (obrigatória) e «AI» (incremento automático) se precisares.
4. Em «Chaves Estrangeiras», carrega em «+ FK» e escolhe a coluna, a «Tab. Ref.» e a «Col. Ref.».
5. Carrega em «Guardar». O botão só funciona com o nome da tabela preenchido.

**Resultado:** a tabela nova aparece na barra lateral.

## Renomear uma tabela

1. Na barra lateral, carrega com o botão direito na tabela e escolhe «Renomear».
2. Escreve o novo nome e confirma.

## Apagar uma tabela

1. Na barra lateral, carrega com o botão direito na tabela e escolhe «Apagar».
2. Lê o aviso e carrega no botão de confirmar.

**Resultado:** a tabela e todos os seus dados são apagados. Enter, Escape ou um clique fora da confirmação cancelam.

## Compactar a base de dados

«Ficheiro → Compactar DB» corre o `VACUUM`, que reorganiza o ficheiro e recupera o espaço livre. Pede confirmação: Enter sem mudar o foco, Escape ou um clique fora cancelam. Em bases grandes pode demorar.

**Resultado:** «A base de dados foi compactada com sucesso.»

## Ver o diagrama ER

«Tabela → Diagrama ER» mostra as tabelas e as chaves estrangeiras entre elas. Arrasta as tabelas pelo cabeçalho para organizar o diagrama.

## Verificar a integridade da base

«Ficheiro → Verificar integridade», ou o botão com o mesmo nome na barra lateral. Corre o `PRAGMA integrity_check` e o `PRAGMA foreign_key_check`, sem alterar a base. Em bases grandes pode demorar.

**Resultado:** uma janela diz que não foram encontrados problemas, ou lista-os:

- **Chave estrangeira partida:** a tabela, a linha e a tabela referida.
- **Ficheiro corrompido:** as mensagens do SQLite, em inglês.

A lista mostra até 100 problemas de cada verificação. Se o ficheiro estiver corrompido, guarda uma cópia antes de o alterar.
