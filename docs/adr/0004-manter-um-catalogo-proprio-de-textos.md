# 0004 Manter um catálogo próprio de textos, com línguas em BCP 47

- Estado: aceite (2026-12-24)
- Contexto: a interface existe em português europeu e em inglês (#21). Os textos estão numa struct (`T`, em `src/localization.rs`), com uma constante por língua. O rascunho da diretriz de internacionalização (engineering-handbook#165) indica o Fluent como candidato em Rust, e adotá-lo seria uma dependência nova.
- Decisão: manter o catálogo próprio, declarado por uma macro. Frases completas com parâmetros nomeados; o singular usa-se só com 1. As línguas são `pt-PT` e `en-GB`, reconhecidas pela primeira parte do código; `pt-PT` é a língua de recurso. A tradução dos erros dos dados fica na interface (diretriz de arquitetura).
- Consequências: + um texto em falta numa língua não compila; + sem dependências nem ficheiros de tradução a distribuir; + testes confirmam a paridade dos parâmetros, e a pseudolocalização mostra o texto fora do catálogo;
  − cada frase com plural precisa de código próprio; − uma língua com mais formas de plural do que o português e o inglês obriga a rever a decisão; − traduzir exige mexer no código.
- Alternativas: Fluent (rejeitada: dependência nova para duas línguas com plurais simples); ficheiros por língua lidos em execução (rejeitada: perde a verificação na compilação); `en-US` (rejeitada: os textos em inglês já usavam a grafia britânica).
- Validação: rever antes de acrescentar uma terceira língua.
