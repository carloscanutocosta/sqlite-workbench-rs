# Regras da interface

O que se cumpre ao mexer na interface. Como a interface é (zonas, cores, componentes) está no [design](../design.md); a acessibilidade está em `accessibility.md`.

## Ações destrutivas

- Passam pela confirmação partilhada (`show_destructive_confirm`), com teste. Qualquer ação nova que apague ou substitua dados é confirmada. **Regra.**

## Aspeto

- Vermelho só para o que apaga dados. **Regra.**
- Sem cores fixas que só funcionem num dos temas. **Regra.**
- Sem diálogos encadeados. **Regra.**

## Construção

- Escolher os componentes do egui antes de desenhar à mão. **Recomendação.**
- Escolher a estrutura existente (menus, barra lateral, separadores) antes de criar zonas novas. **Recomendação.**
- Em caso de dúvida, a tabela de dados é o centro. **Recomendação.**
