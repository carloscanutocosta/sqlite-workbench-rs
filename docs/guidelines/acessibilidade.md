# Acessibilidade

As interfaces cumprem a **WCAG 2.1, nível AA**, a referência da norma EN 301 549 exigida à Administração Pública pelo Decreto-Lei n.º 83/2018. Muitos utilizadores têm mais de 50 anos, usam ampliação, teclado ou leitor de ecrã.

## Requisitos (Regra, salvo indicação)

| Tema | Requisito | Critério WCAG |
|---|---|---|
| Nome acessível | Todo o controlo tem nome (`<label>`, `aria-label`) | 4.1.2 |
| Teclado | Tudo operável por teclado, ordem lógica, sem armadilhas | 2.1.1, 2.1.2, 2.4.3 |
| Foco | Foco sempre visível; diálogos devolvem o foco ao fechar | 2.4.7 |
| Contraste | 4,5:1 para texto normal; 3:1 para texto grande e componentes | 1.4.3, 1.4.11 |
| Cor | Informação nunca só pela cor | 1.4.1 |
| Imagens | Texto alternativo com significado; decorativas escondidas | 1.1.1 |
| Formulários | Instruções antes do campo; erros em texto, associados ao campo, com sugestão | 3.3.1, 3.3.2, 3.3.3 |
| Estrutura | Cabeçalhos por ordem; `lang="pt-PT"` | 1.3.1, 3.1.1 |
| Ampliação | 200% de zoom e 320 px de largura sem perda de conteúdo | 1.4.4, 1.4.10 |
| Tempo | Sem limites de tempo não ajustáveis | 2.2.1 |

## Linguagem

Frases curtas, voz ativa, termos do dia a dia; o termo jurídico aparece com explicação quando é necessário. **Regra.**

## Verificação

- Testes de componentes com `axe` (sem violações novas). **Obrigatório** (CI).
- Antes de uma versão: percorrer os fluxos principais só com teclado e com um leitor de ecrã (NVDA ou Orca). **Regra.**
- Os testes automáticos cobrem só parte dos critérios WCAG (teclado, foco, ordem de leitura e clareza da linguagem precisam de teste manual). **Recomendação:** descrever no PR o que foi testado à mão.
