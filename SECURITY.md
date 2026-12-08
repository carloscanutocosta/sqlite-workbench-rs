# Política de segurança

## Versões suportadas

| Versão | Recebe correções de segurança |
| --- | --- |
| a mais recente (0.1.x) | sim |
| anteriores | não |

## Reportar uma vulnerabilidade

Não abras uma issue pública. Usa o [reporte privado de vulnerabilidades do GitHub](../../security/advisories/new).

Inclui:

- a versão afetada;
- a descrição e o impacto;
- os passos para reproduzir.

## O que acontece a seguir

1. Confirmamos a receção em 5 dias úteis.
2. Avaliamos o relatório e dizemos se o aceitamos.
3. Combinamos contigo a data de divulgação, normalmente até 90 dias.
4. Publicamos a correção e um aviso de segurança, com o teu nome, se quiseres.

## Fora do âmbito

- Versões não suportadas.
- Vulnerabilidades em dependências que já têm aviso público: atualiza a dependência. O `cargo deny` corre na CI em cada PR; as exceções aceites estão no [ADR 0001](docs/adr/0001-aceitar-excecoes-do-cargo-deny-vindas-do-egui.md).
- Uma base de dados SQLite que a própria pessoa abre: a aplicação executa o SQL que lhe é dado, com as permissões de quem a usa.
