# Como instalar o SQLite Workbench

No fim, tens o SQLite Workbench a correr no teu computador, sem instalador: a aplicação é um só executável.

## Antes de começar

- Windows 10 ou 11, de 64 bits; ou Linux de 64 bits com ambiente gráfico. O pacote de Linux publicado precisa da GLIBC 2.43 ou superior; numa distribuição mais antiga, como o Linux Mint 22, compila a partir do código (ver [Se correr mal](#se-correr-mal)).
- Os ficheiros estão na página [Releases](https://github.com/carloscanutocosta/sqlite-workbench-rs/releases). Escolhe a versão mais recente.

| Ficheiro | Para quê |
| --- | --- |
| `sqlite-workbench-rs-<versão>-windows-x64.exe` | o executável de Windows, pronto a abrir |
| `sqlite-workbench-rs-<versão>-windows-x64.zip` | o executável de Windows com as licenças |
| `sqlite-workbench-rs-<versão>-linux-x64.tar.gz` | o executável de Linux com as licenças |
| `SHA256SUMS.txt` | os SHA-256 de todos os ficheiros, para confirmar que chegaram inteiros |

Até à versão 0.1.2, os nomes não tinham `-x64` e não havia `.exe` solto nem `SHA256SUMS.txt`.

## Passos no Windows

**1. Descarrega o `.exe`** (ou o ZIP, se quiseres as licenças junto) e o `SHA256SUMS.txt`, para a mesma pasta.

**2. Confirma o SHA-256** (opcional), no PowerShell, nessa pasta:

```powershell
(Get-FileHash .\sqlite-workbench-rs-<versão>-windows-x64.exe -Algorithm SHA256).Hash.ToLower()
Select-String "windows-x64.exe" .\SHA256SUMS.txt
```

Deves ver: o mesmo valor nas duas linhas.

**3. Põe o executável numa pasta tua**, por exemplo `Documentos\SQLite Workbench`, e abre-o.

Deves ver: a janela «SQLite Workbench v<versão>». Na primeira vez, o SmartScreen pode mostrar «O Windows protegeu o computador», porque o executável não tem assinatura digital: escolhe «Mais informações» e depois «Executar mesmo assim».

## Passos no Linux

**1. Descarrega o `.tar.gz` e o `SHA256SUMS.txt`** para a mesma pasta.

**2. Confirma, extrai e abre:**

```bash
sha256sum -c --ignore-missing SHA256SUMS.txt
tar -xzf sqlite-workbench-rs-<versão>-linux-x64.tar.gz
cd sqlite-workbench-rs-<versão>-linux-x64
./sqlite-workbench-rs
```

Deves ver: `sqlite-workbench-rs-<versão>-linux-x64.tar.gz: OK` e depois a janela «SQLite Workbench v<versão>».

## Confirmar

O título da janela mostra a versão. Abre uma base de dados em «Ficheiro → Carregar .DB».

## Se correr mal

| Se… | Faz |
| --- | --- |
| o SHA-256 não coincide | apaga o ficheiro e descarrega-o outra vez; se continuar diferente, não o abras e abre uma issue |
| no Linux, `error while loading shared libraries` | instala as bibliotecas gráficas que faltam (o nome aparece na mensagem) com o gestor de pacotes da distribuição |
| no Linux, ``version `GLIBC_2.43' not found`` | a distribuição é mais antiga do que a usada para compilar o pacote. Na mesma release, descarrega «Source code» (`.zip` ou `.tar.gz`), extrai, e na pasta extraída corre `cargo build --release --locked`, com os [pré-requisitos](manuals/development/README.md#pré-requisitos) para Linux; não é preciso o Git. O executável fica em `target/release/` |
| no Windows, o antivírus bloqueia o executável | confirma que o descarregaste da página Releases do projeto e que o SHA-256 coincide, e autoriza-o no antivírus |

## A seguir

- [Manual do utilizador](manuals/user/)
- Para atualizar, descarrega a versão nova e substitui o executável. As preferências ficam nos ficheiros JSON ao lado do executável: mantém-nos.
