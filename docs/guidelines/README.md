# Diretrizes do projeto

Como se constrói este projeto: arquitetura, código, testes e requisitos transversais. Servem quem contribui, qualquer que seja o método de trabalho, e servem também como contexto para assistentes de IA.

## Como ler

Cada diretriz diz **o que** se faz neste projeto, **porquê**, com um exemplo, e **como é verificada**. Não resume livros: aplica princípios conhecidos (Clean Code, arquitetura hexagonal, SOLID, DDD, TDD) às decisões concretas deste repositório.

Cada regra tem um nível:

| Nível | Significado | Verificação |
|---|---|---|
| **Obrigatório** | Sem exceções sem ADR | Automática (CI, lints) |
| **Regra** | Cumpre-se salvo justificação no PR | Revisão |
| **Recomendação** | Boa prática; o revisor pode sugerir | Revisão, sem bloquear |

## Índice

| Diretriz | Ler quando | Resumo |
|---|---|---|
| [arquitetura.md](arquitetura.md) | Criar módulos, mexer no acesso aos dados ou em dependências entre módulos | Adaptada: um só crate; só o `db.rs` usa o SQLite; operações longas fora da interface |
| [codigo.md](codigo.md) | Sempre | Nomes, funções, erros, `unsafe`, comentários, TypeScript |
| [testes.md](testes.md) | Sempre que há comportamento novo ou defeito | Adaptada: teste primeiro; nomes em inglês; onde vivem os testes |
| [acessibilidade.md](acessibilidade.md) | Qualquer alteração à interface | WCAG 2.1 AA (EN 301 549) |

As diretrizes referem-se umas às outras pelo nome do ficheiro, sem ligação, porque cada projeto inclui só as que se aplicam. Este índice lista as que existem.

## Alterar as diretrizes

As diretrizes mudam por pull request, como o código. Uma regra que passe a "Obrigatório" entra com a verificação automática no mesmo PR. Uma mudança de arquitetura entra com um ADR.

Para mudar uma diretriz padrão só neste projeto, declara-a como adaptada em `scripts/norma.conf` (`adaptadas = dominio.md arquitetura.md`), no mesmo PR. As diretrizes próprias do projeto não se declaram. O `scripts/verificar.sh` avisa, sem falhar, das diretrizes padrão que ficaram diferentes da norma, se houver uma cópia local dela.
