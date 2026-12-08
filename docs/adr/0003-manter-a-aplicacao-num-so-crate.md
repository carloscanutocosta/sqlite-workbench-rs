# 0003 Manter a aplicação num só crate

- Estado: aceite (2026-12-08)
- Contexto: a diretriz de arquitetura da norma (`project-starter`, opcional `rust`) prevê portas e adaptadores em crates separados (`dominio`, `aplicacao`, adaptadores), verificados pelo `scripts/camadas.conf`. Esta aplicação tem cerca de 3500 linhas num só crate, sem regras de negócio próprias: é uma interface sobre o SQLite. A separação que importa já existe: só o `src/db.rs` usa o `rusqlite`, e o `src/db.rs` não depende do egui.
- Decisão: manter um só crate, com a fronteira entre a interface (`src/app/`, `src/dialogs.rs`) e os dados (`src/db.rs`) escrita como regra na diretriz de arquitetura, declarada adaptada em `scripts/norma.conf`. Sem `scripts/camadas.conf`, porque não há crates interiores para verificar.
- Consequências: + a estrutura continua simples para o tamanho do projeto; + a regra que importa fica escrita;
  − a fronteira verifica-se na revisão, não na CI; − testar a interface sem SQLite exigiria introduzir uma porta mais tarde.
- Alternativas: dividir em crates como na norma (rejeitada: reorganização grande sem regras de negócio que a justifiquem); não ter diretriz de arquitetura (rejeitada: a fronteira interface/dados deixaria de estar escrita).
- Validação: rever se aparecer uma segunda interface (CLI) ou regras de negócio no `db.rs`.
