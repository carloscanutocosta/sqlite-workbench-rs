# Política de segurança

## Versões suportadas

| Versão | Recebe correções de segurança |
| --- | --- |
| a [mais recente](https://github.com/carloscanutocosta/sqlite-workbench-rs/releases/latest) | sim |
| anteriores | não |

## Reportar uma vulnerabilidade

Não abras uma issue pública. Usa o [reporte privado de vulnerabilidades do GitHub](../../security/advisories/new).

Inclui:

- a versão afetada;
- a descrição e o impacto;
- os passos para reproduzir.

## Ficheiros preparados por terceiros

A aplicação abre ficheiros que podem vir de outras pessoas. É uma vulnerabilidade, e deve ser reportada, um ficheiro (base de dados ou CSV) que, ao ser aberto ou usado na aplicação, execute código ou a faça escrever onde não deve.

## O que acontece a seguir

1. Confirmamos a receção em 5 dias úteis.
2. Avaliamos o relatório e dizemos se o aceitamos.
3. Combinamos contigo a data de divulgação, normalmente até 90 dias.
4. Publicamos a correção e um aviso de segurança, com o teu nome, se quiseres.

## Fora do âmbito

- Versões não suportadas.
- Vulnerabilidades em dependências que já têm aviso público: atualiza a dependência. O `cargo deny` corre na CI em cada PR; as exceções aceites estão no [ADR 0001](docs/adr/0001-aceitar-excecoes-do-cargo-deny-vindas-do-egui.md).
- O SQL que a própria pessoa escreve no separador «SQL»: a aplicação executa-o tal como está, com as permissões de quem a usa.
