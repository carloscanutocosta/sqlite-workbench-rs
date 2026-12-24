# Código

Código legível por quem chega amanhã ao projeto. As regras abaixo traduzem Clean Code para Rust e TypeScript neste repositório; o que for verificável está nos lints.

## Lints do workspace (Obrigatório)

```toml
# Cargo.toml (raiz)
[workspace.lints.rust]
unsafe_code = "forbid"          # exceção só com ADR e crate próprio
missing_docs = "warn"           # API pública documentada

[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
todo = "deny"
dbg_macro = "deny"
print_stdout = "deny"           # usar tracing/log; um crate de CLI pode permitir com #![allow(clippy::print_stdout)]
```

Cada crate herda com `[lints] workspace = true`. Nos testes, `#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]`.

## Nomes

- Nomes dizem a intenção: `prazo_termina_em`, não `calc2`. Booleanos como pergunta: `esta_assinado`. **Regra.**
- Sem abreviaturas que não sejam do domínio (`nif` sim, `doc_mgr` não). **Regra.**
- Termos de domínio segundo o glossário da diretriz de domínio (`dominio.md`), se existir. **Regra.**

## Funções e módulos

- Uma função faz uma coisa ao mesmo nível de abstração. Se precisas de um comentário a separar "partes", são funções. **Regra.**
- Referência: funções até ~40 linhas e módulos até ~400 linhas; acima disso, o revisor pergunta porquê. **Recomendação.**
- Sem efeitos escondidos: uma função chamada `validar` não grava nada. **Regra.**
- Parâmetros: mais de 4 sugere um tipo próprio (`OpcoesDeExportacao`). **Recomendação.**

## Erros

- Bibliotecas: erros tipados com `thiserror`, um `enum` por módulo ou crate, com variantes que o chamador consegue tratar. **Regra.**
- Binários e `src-tauri`: `anyhow` é aceitável na fronteira, com contexto (`.context("ao abrir o PDF")`). **Regra.**
- Nunca engolir erros (`let _ = …` ou `.ok()` sem razão escrita). **Regra.**
- Mensagens de erro para o utilizador em português claro, sem detalhes internos nem dados pessoais. **Regra.**

## Comentários e documentação

- Comentários explicam **porquê** (decisão, norma, armadilha), não **o quê**. **Regra.**
- Itens públicos têm `///` com um exemplo quando o uso não é óbvio; os exemplos são testes (`cargo test --doc`). **Regra.**
- Código com fundamento legal segue a diretriz de base legal (`base-legal.md`), se existir. **Obrigatório.**

## TypeScript (`core-ui`)

- `strict: true`; sem `any`, sem `as` para calar o compilador, sem `// @ts-ignore`. **Obrigatório** (ESLint na CI).
- Componentes funcionais pequenos; estado local por omissão, estado global só quando partilhado. **Regra.**
- Tipos partilhados com o backend gerados ou definidos num só sítio (`core-ui/src/tipos/`). **Regra.**

## Formatação

`rustfmt` e `prettier` com a configuração do repositório. Não se discute formatação na revisão. **Obrigatório.**
