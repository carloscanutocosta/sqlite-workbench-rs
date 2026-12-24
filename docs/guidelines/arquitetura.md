# Arquitetura

Diretriz adaptada: a norma prevê portas e adaptadores em crates separados; este projeto é uma aplicação pequena num só crate ([ADR 0003](../adr/0003-manter-a-aplicacao-num-so-crate.md)). Mantém-se a ideia central: o acesso aos dados fica separado da interface, e as dependências apontam num só sentido.

## Módulos

```
        ┌──────────────────────────────┐
        │  main.rs (composição)        │  cria a janela e a App
        └──────────────┬───────────────┘
        ┌──────────────▼───────────────┐
        │  app/, dialogs.rs (interface)│  egui; reage ao utilizador
        └──────┬──────────────┬────────┘
   ┌───────────▼───┐   ┌──────▼──────────┐
   │ db.rs (dados) │   │ localization.rs │
   │ rusqlite      │   │ textos          │
   └───────────────┘   └─────────────────┘
```

| Módulo | Pode depender de | Não pode depender de |
|---|---|---|
| `db` | `std`, `rusqlite`, `serde`, `csv` | `egui`, `eframe`, `app`, `dialogs` |
| `localization` | `std`, `serde` | qualquer outro módulo |
| `dialogs` | `db`, `localization`, egui | `app` |
| `app` | todos os anteriores, egui, `rfd` | — |
| `main` | `app` | — |

- **Os dados devolvem códigos, a interface escreve as frases:** o `db.rs` devolve um `DbError` com parâmetros, e a tradução vive em `src/app/error_text.rs`. Nem o `db` nem o `localization` conhecem o outro. **Regra.**
- **Só o `db.rs` usa o `rusqlite`.** A interface chama o `DatabaseManager`, nunca escreve SQL para os seus próprios dados. **Regra.**
- **Valores de quem usa entram como parâmetros** (`?`), nunca concatenados no SQL. Nomes de tabelas e colunas passam pelo escape do `DatabaseManager`. **Regra.**
- **As operações longas não bloqueiam a interface:** correm numa thread com a sua própria ligação ao ficheiro e devolvem o resultado por um tipo `Async*` (`src/app/types.rs`). **Regra.**
- **Ações destrutivas passam pela confirmação partilhada** (`show_destructive_confirm`), com teste. **Regra.**

## SOLID, aplicado a Rust

| Princípio | Neste projeto |
|---|---|
| Responsabilidade única | Um ficheiro por painel ou separador em `src/app/`; o acesso aos dados só no `db.rs`. Um ficheiro que mistura desenho, regras e SQL divide-se. |
| Aberto/fechado | Variantes conhecidas e fechadas: `enum` + `match` exaustivo (`ActiveTab`, `InputAction`, `Language`). |
| Segregação de interfaces | Funções pequenas no `DatabaseManager`, uma por operação. |
| Inversão de dependências | Ainda não há traits entre a interface e os dados; se for preciso testar a interface sem SQLite, introduz-se uma porta (com ADR). |

## Quando rever

Se o `db.rs` passar a ter regras de negócio próprias, ou se for preciso outra interface (por exemplo, uma CLI), a separação em crates (`dominio`, `aplicacao`, adaptadores) volta a compensar: escreve-se um ADR que substitui o 0003.
