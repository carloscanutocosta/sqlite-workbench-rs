# Como instalar o SQLite Workbench

No fim, tens o SQLite Workbench a correr no teu computador, sem instalador: a aplicação é um só executável.

## Antes de começar

- Windows 10 ou 11, de 64 bits; ou Linux de 64 bits com ambiente gráfico.
- Os ficheiros estão na página [Releases](https://github.com/carloscanutocosta/sqlite-workbench-rs/releases). Escolhe a versão mais recente.

## Passos no Windows

**1. Descarrega o ZIP de Windows** (`sqlite-workbench-rs-<versão>-windows.zip`).

**2. Extrai o ZIP** para uma pasta tua, por exemplo `Documentos\SQLite Workbench`.

**3. Abre `sqlite-workbench-rs.exe`.**

Deves ver: a janela «SQLite Workbench v<versão>». Na primeira vez, o SmartScreen pode mostrar «O Windows protegeu o computador», porque o executável não tem assinatura digital: escolhe «Mais informações» e depois «Executar mesmo assim».

## Passos no Linux

**1. Descarrega o ficheiro de Linux** (`sqlite-workbench-rs-<versão>-linux.tar.gz`).

**2. Extrai e abre:**

```bash
tar -xzf sqlite-workbench-rs-<versão>-linux.tar.gz
cd sqlite-workbench-rs-<versão>-linux
./sqlite-workbench-rs
```

Deves ver: a janela «SQLite Workbench v<versão>».

## Confirmar

O título da janela mostra a versão. Abre uma base de dados em «Ficheiro → Carregar .DB».

## Se correr mal

| Se… | Faz |
| --- | --- |
| no Linux, `error while loading shared libraries` | instala as bibliotecas gráficas que faltam (o nome aparece na mensagem) com o gestor de pacotes da distribuição |
| no Windows, o antivírus bloqueia o executável | confirma que o descarregaste da página Releases do projeto e autoriza-o no antivírus |

## A seguir

- [Manual do utilizador](manuals/user/)
- Para atualizar, descarrega a versão nova e substitui o executável. As preferências ficam nos ficheiros JSON ao lado do executável: mantém-nos.
