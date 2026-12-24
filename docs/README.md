# Documentação de SQLite Workbench

Esta pasta guarda a documentação do projeto: a conceção, a arquitetura, as decisões, os guias e os manuais. Os documentos descrevem o projeto; as diretrizes, em `guidelines/`, dizem o que se tem de cumprir. Cada facto está num só sítio, e os outros ligam para lá.

Cada documento é uma unidade de informação: trata um assunto e trata-o por inteiro. O tamanho é só um sinal para rever: acima de 150 a 200 linhas, pergunta se ainda é um só assunto. Se for, fica inteiro; se forem vários, separam-se por assunto, nunca por contagem de linhas. **Recomendação.**

Na raiz do repositório ficam só os ficheiros que as ferramentas e as convenções procuram lá: o `README.md`, o `CONTRIBUTING.md`, o `SECURITY.md`, o `CHANGELOG.md`, o `ROADMAP.md` e o `ARCHITECTURE.md`. O `ARCHITECTURE.md` é o resumo da arquitetura e liga para o detalhe, que fica em `architecture/`. A licença existe só em inglês (`LICENSE`): as outras versões linguísticas da EUPL têm igual valor e estão na [página oficial](https://interoperable-europe.ec.europa.eu/collection/eupl/eupl-text-eupl-12).

## O que vai para aqui

| Assunto | Onde | Para quê |
| --- | --- | --- |
| Conceção | `vision.md`, `requirements.md`, `design.md` | porque o projeto existe, o que deve fazer e como deve parecer e comportar-se |
| Arquitetura | `architecture/` | o detalhe do `ARCHITECTURE.md`: diagramas C4 de nível 3, diagramas de sequência dos fluxos principais, vistas |
| Decisões | `adr/` | uma decisão por ficheiro, com o contexto, a escolha e as consequências |
| Diretrizes | `guidelines/` | como se constrói o projeto: arquitetura, código, testes, acessibilidade |
| Instalação | `installation-guide.md` | o primeiro passo: instalar o programa |
| Manuais | `manuals/user/`, `manuals/reference/`, `manuals/development/` | usar o programa (tarefas); consultar a configuração e os ficheiros; preparar o ambiente e contribuir |
| Testes e evidência | `test-plan.md`, `evidence/` | o que se testa e como; o que foi verificado, onde e com que resultado |
| Operação | `runbooks/` | o que fazer quando algo acontece |
| Traduções | `i18n/` | o README noutras línguas, com o código da língua no nome |

**Manuais:** cada um é uma pasta com um `README.md` de entrada. Com mais de três capítulos, o `README.md` fica com o índice e os capítulos passam a `NN-<tema>.md`. Os manuais descrevem o estado atual; as mudanças vão para o `CHANGELOG.md`.

**Pastas e ficheiros:** uma pasta para cada coleção (`adr/`, `evidence/`, `runbooks/`, `manuals/`…), um ficheiro para cada documento único (`vision.md`, `requirements.md`…).

**Diagramas:** em Mermaid, dentro do documento que explicam, para se verem no GitHub e mudarem no mesmo PR que o código. Os de arquitetura seguem o modelo C4. Cada diagrama tem uma descrição em texto, para quem não o vê.

## Documentos deste projeto

- [Visão](vision.md): porque o projeto existe e o que fica de fora
- [Requisitos](requirements.md): o que a aplicação faz, com critérios de aceitação
- [Design](design.md): como a interface deve parecer e comportar-se
- [Arquitetura](../ARCHITECTURE.md): as partes da aplicação, as fronteiras e os dados
- [Decisões](adr/): os ADR, numerados
- [Diretrizes](guidelines/README.md): fronteiras entre módulos, código, testes, acessibilidade e interface
- [Guia de desenvolvimento](manuals/development/): preparar o ambiente, compilar, testar e contribuir
- [Plano de testes](test-plan.md): o que se testa, onde e o que fica de fora
- [Runbooks](runbooks/): ainda só o modelo (`0000-template.md`)
- [Guia de instalação](installation-guide.md): descarregar e abrir a aplicação
- [Manual do utilizador](manuals/user/): as tarefas, passo a passo
- [Referência](manuals/reference/): a configuração, os ficheiros, os formatos e os atalhos
- README em [português](i18n/README.pt-PT.md) e em [francês](i18n/README.fr.md): traduções do [README](../README.md)
- [Roadmap](../ROADMAP.md) e [Changelog](../CHANGELOG.md): o que se prevê e o que mudou
