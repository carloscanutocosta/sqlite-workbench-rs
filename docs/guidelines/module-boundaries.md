# Fronteiras entre módulos

Diretriz adaptada: a norma prevê portas e adaptadores em crates separados; este projeto é uma aplicação pequena num só crate ([ADR 0003](../adr/0003-manter-a-aplicacao-num-so-crate.md)). Mantém-se a ideia central: o acesso aos dados fica separado da interface, e as dependências apontam num só sentido.

## Módulos

```
        ┌──────────────────────────────┐
        │  main.rs (composição)        │  cria a janela e a App
        └──────────────┬───────────────┘
        ┌──────────────▼───────────────┐
        │  ui/ (interface)             │  egui; reage ao utilizador
        └──────────────┬───────────────┘
        ┌──────────────▼───────────────┐
        │  app/ (aplicação)            │  estado e ações
        └──────┬──────────────┬────────┘
   ┌───────────▼───┐   ┌──────▼──────────┐
   │ db/ (dados)   │   │ i18n/           │
   │ rusqlite      │   │ textos          │
   └───────────────┘   └─────────────────┘
```

| Módulo | Pode depender de | Não pode depender de |
|---|---|---|
| `db` | `std`, `rusqlite`, `serde`, `csv` | `egui`, `eframe`, `app`, `ui` |
| `i18n` | `std`, `serde` | qualquer outro módulo |
| `app` | `db`, `i18n` (a língua) | `egui`, `rfd`, `ui` |
| `ui` | `app`, `db` (tipos), `i18n`, egui, `rfd` | — |
| `main` | `app`, `ui` | — |

O `scripts/verificar.sh` falha se `app`, `db` ou `i18n` usarem `egui`, `eframe`, `rfd` ou `ui` ([ADR 0005](../adr/0005-separar-o-codigo-em-db-i18n-app-e-ui.md)).

- **A interface é uma estrutura à parte:** `ui::Gui` contém o `App` e guarda só o que é do ecrã (menus, mensagem visível, posições do diagrama). Outra interface faz o mesmo sobre o mesmo `App`. **Regra.**
- **A lógica devolve códigos, a interface escreve as frases:** o `db` devolve um `DbError` e o `app` um `Notice`, ambos com parâmetros; a tradução vive em `src/ui/error_text.rs` e `src/ui/notices.rs`. Nem o `db` nem o `i18n` conhecem o outro. **Regra.**
- **O que apaga ou reescreve dados só corre depois de confirmado:** a interface pede com `App::ask`, e só `App::confirm` executa (`src/app/confirmations.rs`). A interface não chama o `db` para alterar dados. **Regra.**
- **A interface escolhe os ficheiros, o `app` recebe caminhos:** as janelas do sistema vivem em `src/ui/file_dialogs.rs`, o que permite testar o `app` sem janela (`src/app/tests.rs`). **Regra.**
- **Só o módulo `db` (`src/db/`) usa o `rusqlite`.** A interface chama o `DatabaseManager`, nunca escreve SQL para os seus próprios dados. **Regra.**
- **Valores de quem usa entram como parâmetros** (`?`), nunca concatenados no SQL. Nomes de tabelas e colunas passam pelo escape do `DatabaseManager`. **Regra.**
- **As operações longas não bloqueiam a interface:** correm numa thread com a sua própria ligação ao ficheiro e devolvem o resultado por um tipo `Async*` (`src/app/state.rs`, `src/app/integrity.rs`). **Regra.**

## SOLID, aplicado a Rust

| Princípio | Neste projeto |
|---|---|
| Responsabilidade única | Um ficheiro por painel, separador ou janela em `src/ui/`; o acesso aos dados só em `db/`, um ficheiro por assunto. Um ficheiro que mistura desenho, regras e SQL divide-se. |
| Aberto/fechado | Variantes conhecidas e fechadas: `enum` + `match` exaustivo (`ActiveTab`, `NameAction`, `PendingAction`, `Language`). |
| Segregação de interfaces | Funções pequenas no `DatabaseManager`, uma por operação. |
| Inversão de dependências | Ainda não há traits entre a interface e os dados; se for preciso testar a interface sem SQLite, introduz-se uma porta (com ADR). |

## Quando rever

Se o `db` passar a ter regras de negócio próprias, ou se for preciso outra interface (por exemplo, uma CLI), a separação em crates (`dominio`, `aplicacao`, adaptadores) volta a compensar: escreve-se um ADR que substitui o 0003.
