# Especificação: Validadores de higiene de tickets (aceite, lista viva, dependência declarada)

## 1. Contexto e Motivação
A auditoria de 2026-12-15 no pacote de revisão da norma achou, à mão, tickets sem critério de aceite, dependências reais não declaradas e o macro sem a lista viva atualizada. Este ticket (lunokhod#25) transforma essa conferência manual em regras do avaliador, sobre o registro local dos tickets: o arquivo `.antigravity/tickets.md`, sincronizado pelo Gossnab (`gn ticket sync`) no formato canônico dele (entradas `## [#<id>] <título>`, seções `### Description` e `### Comments (N)`).

Sem o arquivo sincronizado no repositório, não há registro local a auditar e as três regras passam — a higiene é conferida onde o registro mora.

## 2. As Três Regras
Todas na família GOSPLAN (disciplina de tickets é da camada estratégica), tier 2, escopo `project`:

| Código | Nome | Erro | Dispara quando |
|---|---|---|---|
| GOSPLAN-013 | `TICKET-ACCEPTANCE-CRITERIA-REQUIRED` | `ERR_TICKET_NO_ACCEPTANCE_CRITERIA` | Uma entrada não contém seção de critério de aceite |
| GOSPLAN-014 | `AGGREGATOR-LIVING-LIST-REQUIRED` | `ERR_AGGREGATOR_WITHOUT_LIVING_LIST` | Uma entrada que se declara agregador não mantém lista viva de membros |
| GOSPLAN-015 | `TICKET-DEPENDENCY-DECLARATION-REQUIRED` | `ERR_TICKET_DEPENDENCY_NOT_DECLARED` | Uma entrada cita dependência de outro ticket sem a declaração formal `Depende de:` |

## 3. Decisões (Para a Natasha)
- **Severidade `warn` nas três:**
  - *Decisão:* Higiene de ticket é forma/processo, não estrutura de produto. Pela diretriz de severidades em camadas (lumen/gost#53), forma é `warn`, promovível a bloqueio na auditoria periódica — não erro em toda avaliação.
  - *Alternativa descartada:* `error`. Descartada porque o registro é um snapshot sincronizado; um falso positivo de heurística não pode travar o ciclo como uma violação estrutural trava.
- **Registro auditado = entrada inteira (descrição + comentários):**
  - *Decisão:* As três regras leem a entrada completa do ticket no arquivo sincronizado, não só a descrição. A prática do próprio pacote postou critérios de aceite gerados e a lista viva do macro como **comentários** (auditoria de 2026-12-15); um validador que ignorasse comentários reprovaria o registro que a fábrica considera válido.
  - *Alternativa descartada:* Conferir só o corpo. Descartada pela contradição acima; o ticket #25 pede corpo **ou comentário** explicitamente para a lista viva, e o mesmo critério vale para aceite e dependência.
- **Detecção mecânica de agregador:** a entrada é agregador se o texto contém "agregador" (ou "ticketzão"). A lista viva é considerada presente quando a entrada contém marcador de lista ("lista viva" ou "membros") **e** referencia ao menos 3 tickets distintos além do próprio — o gatilho mecânico do §5.4 (3+ membros).
- **Dependência citada × declarada:** são "citadas" as referências `#<id>` em linhas de contexto de dependência (`depende de/do`, `bloqueado por`, `aguarda`, `após`, `depois de/do`); são "declaradas" as referências em linhas `Depende de:`. Citação fora do conjunto declarado é violação, nomeando o ticket e a dependência.
- **Heurísticas assumidas:** as três regras são heurísticas de texto sobre um snapshot — falsos positivos se resolvem escrevendo o aceite, a lista ou a declaração de verdade, que é exatamente o comportamento que a higiene quer induzir.

## 4. Comportamento Esperado
| Caso | GOSPLAN-013 | GOSPLAN-014 | GOSPLAN-015 |
|---|---|---|---|
| Sem `.antigravity/tickets.md` | passa | passa | passa |
| Entrada com seção de aceite | passa | — | — |
| Entrada sem seção de aceite | `warn` nomeando o ticket | — | — |
| Agregador com lista viva (3+ membros) | — | passa | — |
| Agregador sem lista viva | — | `warn` nomeando o ticket | — |
| Ticket comum (não agregador) | — | passa | — |
| Dependência citada e declarada (`Depende de:`) | — | — | passa |
| Dependência citada sem declaração | — | — | `warn` nomeando ticket e dependência |
| Ticket sem menção a dependência | — | — | passa |

## 5. Testes do Avaliador
Fixtures em diretórios temporários com `.antigravity/tickets.md` escrito à mão no formato do Gossnab e catálogos-fixture montados das definições reais das regras (sem cópia de script), um caso violador e um conforme por regra, conforme o critério de aceite do ticket.
