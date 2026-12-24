# Acessibilidade

As interfaces cumprem a **[WCAG 2.2](https://www.w3.org/TR/WCAG22/), nível AA**. Muitos utilizadores têm mais de 50 anos, usam ampliação, teclado ou leitor de ecrã.

## Enquadramento

- **Lei:** o [Decreto-Lei n.º 83/2018](https://data.diariodarepublica.pt/eli/dec-lei/83/2018/10/19/p/dre/pt/html) obriga o setor público nos sítios web e nas aplicações móveis, e presume a conformidade pelas normas harmonizadas citadas no Jornal Oficial da União Europeia. Não abrange, por si, o software de _desktop_: aplicamos o mesmo nível por ser a referência para qualquer interface.
- **Norma:** a [EN 301 549 V4.1.1](https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf) (2026-09) está alinhada com a WCAG 2.2; ao software que não é web aplica-se a cláusula 11.
- **Referência legal:** enquanto a citação da V4.1.1 no Jornal Oficial não estiver confirmada (não estava a 2026-12-24), conta a V3.2.1, que assenta na WCAG 2.1. Cumprir a 2.2 AA cobre a 2.1 AA, exceto o critério 4.1.1, que a 2.2 retirou.

## Requisitos (Regra, salvo indicação)

| Tema | Requisito | Critério WCAG |
|---|---|---|
| Nome acessível | Todo o controlo tem nome (`<label>`, `aria-label`) | 4.1.2 |
| Teclado | Tudo operável por teclado, ordem lógica, sem armadilhas | 2.1.1, 2.1.2, 2.4.3 |
| Foco | Foco sempre visível e nunca totalmente tapado por outro conteúdo; diálogos devolvem o foco ao fechar | 2.4.7, 2.4.11 |
| Alvos | Pelo menos 24 × 24 px, ou espaçados de modo a não se confundirem (com as exceções do critério) | 2.5.8 |
| Arrastar | O que se faz a arrastar faz-se também sem arrastar, com um só ponteiro, salvo se arrastar for essencial | 2.5.7 |
| Contraste | 4,5:1 para texto normal; 3:1 para texto grande e componentes | 1.4.3, 1.4.11 |
| Cor | Informação nunca só pela cor | 1.4.1 |
| Imagens | Texto alternativo com significado; decorativas escondidas | 1.1.1 |
| Formulários | Instruções antes do campo; erros em texto, associados ao campo, com sugestão | 3.3.1, 3.3.2, 3.3.3 |
| Estrutura | Cabeçalhos por ordem; `lang="pt-PT"` | 1.3.1, 3.1.1 |
| Ampliação | 200% de zoom e 320 px de largura sem perda de conteúdo | 1.4.4, 1.4.10 |
| Tempo | Sem limites de tempo não ajustáveis | 2.2.1 |
| Repetição | O que já foi dado num processo não se volta a pedir: preenche-se ou escolhe-se | 3.3.7 |
| Autenticação | Sem testes de memória ou de cálculo; aceita gestores de palavras-passe e colar | 3.3.8 |
| Ajuda (só web) | A ajuda aparece no mesmo sítio em todas as páginas | 3.2.6 |

## Linguagem

Frases curtas, voz ativa, termos do dia a dia; o termo jurídico aparece com explicação quando é necessário. **Regra.**

## Verificação

- Testes de componentes com `axe` (sem violações novas). **Obrigatório** (CI).
- Antes de uma versão: percorrer os fluxos principais só com teclado e com um leitor de ecrã (NVDA ou Orca). **Regra.**
- Os testes automáticos cobrem só parte dos critérios WCAG (teclado, foco, ordem de leitura e clareza da linguagem precisam de teste manual). **Recomendação:** descrever no PR o que foi testado à mão.
