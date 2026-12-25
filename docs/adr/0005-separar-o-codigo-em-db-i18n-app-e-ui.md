# 0005 Separar o código em `db`, `i18n`, `app` e `ui`

- Estado: aceite (2026-12-25)
- Contexto: em `src/app/` misturavam-se o estado e as ações da aplicação com o desenho em `egui`, o que impede testar a lógica sem interface; quatro ficheiros passavam das 400 linhas de referência. O [ADR 0003](0003-manter-a-aplicacao-num-so-crate.md) fixou um só crate com a fronteira entre interface e dados.
- Decisão: manter um só crate, com quatro módulos, e as dependências num só sentido:
  - `db`: acesso ao SQLite; não depende de nenhum outro;
  - `i18n`: línguas e textos; não depende de nenhum outro;
  - `app`: estado, ações, operações em segundo plano e preferências; depende de `db` e, para a língua, de `i18n`, e não usa `egui`;
  - `ui`: tudo o que desenha com `egui`, incluindo a tradução dos erros; depende de `app`, `db` (tipos) e `i18n`.

  Faz-se em dois passos ([#40](https://github.com/carloscanutocosta/sqlite-workbench-rs/issues/40)): primeiro só mover e dividir os ficheiros, sem mudar o comportamento; depois separar a lógica do desenho, até `app` não depender do `egui` nem de `ui`.
- Consequências: + cada assunto tem um sítio; + a lógica passa a poder ser testada sem interface (depois do passo 2);
  − a separação entre pastas não é imposta pelo compilador: o `scripts/verificar.sh`, que corre na CI, falha se `app`, `db` ou `i18n` usarem a interface.
- Alternativas: dividir em crates (rejeitada pelas razões do ADR 0003); manter os textos dentro de `ui` (rejeitada: `app` guarda a língua nas preferências e passaria a depender da interface).
- Validação: os 40 testes passam depois de mover o código (2026-12-25), sem alterar o que verificam. Depois do passo 2, `app`, `db` e `i18n` não usam `egui`, `eframe`, `rfd` nem `ui`, e o `app` tem testes sem janela.
