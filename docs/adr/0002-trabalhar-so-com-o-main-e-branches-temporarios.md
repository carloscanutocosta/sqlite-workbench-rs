# 0002 Trabalhar só com o main e branches temporários

- Estado: aceite (2026-11-08)
- Contexto: o projeto tinha dois branches permanentes, `main` e `devel`, que tinham de ser sincronizados nos dois sentidos. É fácil esquecer: uma correção do tema da tabela de dados ficou sete meses no `devel` sem chegar ao `main`. O projeto tem uma só pessoa a desenvolver, e a CI só verifica o `main` e os PRs para o `main`.
- Decisão: o `main` é o único branch permanente. Cada assunto tem um branch temporário, criado a partir do `main` atualizado, que entra por PR e se apaga depois do merge. Uma experiência também vai para um branch temporário: se der resultado, segue para PR; se não, apaga-se. O `devel` foi abandonado.
- Consequências: + um só sítio com a versão que funciona, verificado pela CI; + menos passos e nada para sincronizar;
  − não há um sítio para juntar várias alterações e testá-las em conjunto antes de uma versão.
- Alternativas: manter o `devel` como branch de integração (rejeitada: acrescenta passos a uma só pessoa e já deixou uma correção esquecida).
- Validação: rever se o projeto passar a ter várias pessoas a contribuir, ou se for preciso testar várias alterações em conjunto antes de uma versão.
