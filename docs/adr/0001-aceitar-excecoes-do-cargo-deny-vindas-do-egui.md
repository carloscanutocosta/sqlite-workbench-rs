# 0001 Aceitar as exceções do cargo-deny que vêm do egui

- Estado: aceite (2026-12-08)
- Contexto: a política de dependências (`deny.toml`) só aceita licenças compatíveis com a EUPL-1.2 e recusa crates sem manutenção. O `cargo deny check` falha em dois pontos que não dependem deste projeto, mas do egui, a biblioteca da interface:
  - o crate `epaint_default_fonts` embute as fontes por omissão do egui, com as licenças `OFL-1.1` e `Ubuntu-font-1.0`, além de `MIT OR Apache-2.0`;
  - quatro crates sem manutenção chegam pelo egui: `ttf-parser` (RUSTSEC-2026-0192, pelo `winit`) e `zvariant`, `zbus_names` e `zvariant_derive` (RUSTSEC-2026-0370, RUSTSEC-2026-0371 e RUSTSEC-2026-0372, pelo `accesskit_unix`, a acessibilidade em Linux). Nenhum destes avisos é uma vulnerabilidade.
- Decisão: aceitar as duas licenças só para o `epaint_default_fonts` (`[licenses] exceptions`) e ignorar só estes quatro avisos, cada um com o motivo (`[advisories] ignore`). O resto da política fica como no modelo.
- Consequências: + a CI verifica as licenças e os avisos de todas as outras dependências, e falha com qualquer aviso novo; + as exceções estão escritas e limitadas a cada caso;
  − as fontes distribuem-se com o executável sob a OFL-1.1 e a Ubuntu Font Licence, que permitem embuti-las numa aplicação, mas não vendê-las sozinhas; − os quatro crates continuam no executável até o egui os substituir.
- Alternativas: retirar as fontes por omissão (rejeitada: muda o aspeto da aplicação e obriga a embutir outras fontes, com as suas licenças); atualizar o egui para a 0.38 (adiada: obriga a rever o código da interface, e não está confirmado que resolva os avisos); aceitar as licenças para todas as dependências (rejeitada: deixaria entrar sem revisão outras dependências com essas licenças).
- Validação: `cargo deny check` passa com esta política (2026-12-08). Rever quando o egui for atualizado: as exceções que deixarem de ser precisas saem do `deny.toml`.
