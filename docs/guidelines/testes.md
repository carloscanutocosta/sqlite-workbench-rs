# Testes

Os testes são a especificação executável do projeto. Escrevê-los primeiro (TDD) obriga a decidir o comportamento antes da implementação e deixa uma prova de que o comportamento existe.

## Regras

- **Comportamento novo começa por um teste que falha.** Correção de defeito começa por um teste que reproduz o defeito. O PR mostra o teste novo; o histórico de commits pode mostrar o teste antes da implementação. **Regra.**
- **Testes existentes não se alteram para fazer passar código novo.** Se um teste está errado, a correção do teste é um commit próprio, com a justificação na mensagem. **Regra.**
- **Sem `#[ignore]` novos** sem referência a uma issue aberta (`#[ignore = "issue #123"]`). **Obrigatório** (CI).
- **Dados de teste sintéticos.** Nunca dados pessoais reais, documentos reais, certificados ou chaves reais. **Obrigatório.**

## Onde vivem

| Tipo | Local | Para quê |
|---|---|---|
| Aceitação | `crates/<crate>/tests/*.rs` | Comportamento observável pela API pública; é o contrato |
| Unitários | `#[cfg(test)] mod tests` em `src/` | Detalhes internos; podem mudar com refatorações |
| Contrato de portas | `crates/aplicacao/tests/contratos/` | Corridos por todos os adaptadores (diretriz de arquitetura, `arquitetura.md`) |
| Propriedades | junto dos de aceitação, com `proptest` | Invariantes: "para qualquer data válida, o prazo nunca termina num sábado" |
| Snapshots | `insta`, em `snapshots/` | Saídas grandes e estáveis; cada alteração de snapshot é revista no PR |
| Interface | `core-ui/src/**/*.test.tsx` | Comportamento de componentes; acessibilidade com `axe` |

## Nomes

O nome descreve o comportamento, em inglês, como o resto do código (ver o `CONTRIBUTING.md`): `escape_cancels`, `click_outside_cancels`. **Regra.**

## Oráculos e vetores

- Quando existe uma ferramenta de referência, o resultado esperado vem dela, não do nosso código: veraPDF para PDF/A, EU DSS para assinaturas. **Regra.**
- Vetores de teste vivem em `spec/vetores/<id>/` com o documento, o resultado esperado, a versão do oráculo e o comando que os gerou (`LEIAME.md`). Vetores existentes não se alteram; um vetor corrigido é um vetor novo. **Regra.**

## Qualidade dos testes

- Cobertura não é objetivo: um teste sem asserções sobe a cobertura e não prova nada. **Regra.**
- Para lógica crítica, correr testes de mutação (`cargo mutants --in-diff`) e tratar mutantes sobreviventes como testes em falta. **Recomendação.**
