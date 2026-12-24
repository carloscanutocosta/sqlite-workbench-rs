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
| [module-boundaries.md](module-boundaries.md) | Criar módulos, mexer no acesso aos dados ou em dependências entre módulos | Um só crate; só o `db.rs` usa o SQLite; operações longas fora da interface |
| [coding.md](coding.md) | Sempre | Nomes, funções, erros, `unsafe`, comentários, TypeScript |
| [test-writing.md](test-writing.md) | Sempre que há comportamento novo ou defeito | Teste primeiro; nomes em inglês; dados sintéticos |
| [accessibility.md](accessibility.md) | Qualquer alteração à interface | WCAG 2.2 AA (EN 301 549) |
| [user-interface.md](user-interface.md) | Qualquer alteração à interface | Confirmação do que apaga; uso da cor; componentes |

As diretrizes referem-se umas às outras pelo nome do ficheiro, sem ligação, porque cada projeto inclui só as que se aplicam. Este índice lista as que existem.

## Nomes

Os ficheiros têm nomes em inglês e o texto é em português. A norma ainda usa nomes em português (engineering-handbook#168): até mudar, o `scripts/verificar.sh` trata as diretrizes com nome novo como próprias do projeto e não as compara.

## Alterar as diretrizes

As diretrizes mudam por pull request, como o código. Uma regra que passe a "Obrigatório" entra com a verificação automática no mesmo PR. Uma mudança de arquitetura entra com um ADR.

Para mudar uma diretriz padrão só neste projeto, declara-a como adaptada em `scripts/norma.conf` (`adaptadas = dominio.md coding.md`), no mesmo PR. As diretrizes próprias do projeto não se declaram. O `scripts/verificar.sh` avisa, sem falhar, das diretrizes padrão que ficaram diferentes da norma, se houver uma cópia local dela.
