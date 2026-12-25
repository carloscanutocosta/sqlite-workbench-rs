# Abrir ou criar uma base de dados

## Abrir uma base de dados

**Antes de começar:** um ficheiro SQLite (`.db`, `.sqlite` ou `.sqlite3`).

1. Abre «Ficheiro → Carregar .DB», ou carrega em «Carregar .DB» na barra lateral.
2. Escolhe o ficheiro. Para ficheiros com outra extensão, escolhe «Todos os ficheiros» no tipo de ficheiro.

**Resultado:** a barra lateral mostra o nome do ficheiro e a lista de «Tabelas». Se a base estiver vazia, aparece «A base de dados está vazia. Pode importar um CSV.»

**Se não funcionar:** se o ficheiro não for uma base SQLite, a aplicação mostra o erro e continua aberta. Confirma que o ficheiro não está aberto noutro programa que o bloqueie.

## Criar uma base de dados

1. Abre «Ficheiro → Nova DB».
2. Escolhe a pasta e o nome do ficheiro.

**Resultado:** a base nova fica aberta, sem tabelas. Para lhe dar conteúdo, cria uma tabela ([Gerir tabelas](06-gerir-tabelas.md)) ou importa um CSV ([Importar e exportar](05-importar-e-exportar.md)).

## Encontrar uma tabela

Escreve parte do nome em «Pesquisar tabela...», na barra lateral. A lista mostra só as tabelas que o contêm. Um clique numa tabela abre-a no separador «Dados».
