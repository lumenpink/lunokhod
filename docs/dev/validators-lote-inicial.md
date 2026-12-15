# Especificação: Lote inicial de validadores (spec efêmera, laudo completo, teste sem asserção)

## 1. Contexto e Motivação
Este ticket (lunokhod#19) entrega o lote inicial de validadores novos do avaliador, um requisito por regra:

1. **Spec efêmera (GOSPLAN-005)** — a regra já existe no catálogo (escopo `project`, `ERR_EPHEMERAL_SPECS_FORBIDDEN`), mas não tinha testes próprios no avaliador. A entrega é a suíte que prova os dois lados: arquivo em `docs/specs/` falha nomeando a regra; ausência passa.
2. **Laudo completo (GOSPLAN-003 + nova GOSPLAN-012)** — a GOSPLAN-003 confere o laudo da ph9 (4 seções, mínimo de 15 linhas) apenas no commit mais recente (escopo `commit-msg`). Falta a conferência em **todo o histórico** (escopo `git-history`): qualquer commit de ph9 com laudo incompleto deve falhar, mesmo soterrado por commits posteriores.
3. **Teste sem asserção (nova KOLLONTAI-019)** — heurística para a linguagem homologada deste ecossistema (Rust): função de teste sem nenhuma chamada de asserção é marcada como `warn` (promovível), porque teste que não afirma nada não prova nada.

## 2. Defeito Achado na Investigação: `gost.count_lines`
A GOSPLAN-003 chama `gost.count_lines(body)` esperando a contagem de linhas de uma **string**, mas o primitivo do motor conta linhas de **arquivo** (retorna 0 para qualquer string que não seja caminho existente). Consequência: a GOSPLAN-003 hoje reprova todo laudo por `ERR_PHASE9_BODY_TOO_SHORT`, e a KOLLONTAI-001 (README ≤ 50 linhas, que também chama `count_lines(content)`) aprova qualquer README. Provado com `lk eval`: `count_lines('linha1\nlinha2\nlinha3')` retorna 0.

- *Decisão:* Corrigir o primitivo no motor com semântica dupla compatível: se o argumento é um arquivo existente, conta as linhas do arquivo (comportamento atual, coberto por teste existente); senão, conta as linhas da própria string. A GOSPLAN-003 passa a funcionar sem mudar o script, e a GOSPLAN-012 usa a mesma chamada.
- *Alternativa descartada:* Reescrever os scripts para contar linhas em Lua puro. Descartada porque o defeito é do primitivo (duas regras já nasceram com a semântica de string), e corrigir script a script deixa a armadilha armada para a próxima regra.
- *Efeito colateral declarado:* A KOLLONTAI-001 volta a medir o README de verdade. Não é escopo deste ticket auditar READMEs; o README deste repositório tem 37 linhas e segue conforme.

## 3. Decisões das Regras Novas (Para a Natasha)
- **GOSPLAN-012 (`PHASE-9-REPORT-HISTORY`, tier 2, escopo `git-history`):**
  - Percorre `gost.git_commits(200)`; para cada commit cujo cabeçalho contém `- ph9)`, confere corpo com 15+ linhas e as quatro seções (mesmos marcadores bilíngues e mesmos códigos `ERR_PHASE9_BODY_TOO_SHORT`/`ERR_PHASE9_SECTIONS_MISSING` da GOSPLAN-003), nomeando o hash do commit infrator nos parâmetros.
  - *Alternativa descartada:* Estender a GOSPLAN-003 para varrer o histórico. Descartada porque o escopo `commit-msg` avalia um commit (o que está sendo criado); misturar as duas janelas na mesma regra confundiria os dois momentos de avaliação.
- **KOLLONTAI-019 (`TEST-WITHOUT-ASSERTION`, tier 3, escopo `project`, severidade `warn`):**
  - Varre os arquivos `.rs` de `gost.list_files()`; divide o conteúdo em blocos por ocorrência de `#[test]`; um bloco é considerado afirmativo se contém chamada de macro de asserção (padrão `assert[%w_]*!`, que cobre `assert!`, `assert_eq!`, `assert_ne!` e `debug_assert*`), `panic!` ou `should_panic`. O primeiro arquivo com bloco sem asserção gera o aviso `ERR_TEST_WITHOUT_ASSERTION` nomeando o arquivo.
  - *Refino da ph7:* o padrão inicial era o substring solto `assert`, que os próprios testes de mutação pegaram em falso negativo — um teste chamado `test_sem_assert` "passava" pelo nome da função. O padrão de macro (`assert...!`) mata esse mutante; chamada de função comum `assert(...)` sem `!` não é a forma homologada e segue gerando o aviso.
  - *Alternativa descartada:* Analisar a AST Rust de verdade. Descartada por custo/desproporção: é uma heurística de higiene promovível a erro no futuro, não um portão de correção; falsos positivos se resolvem com asserção de verdade ou `should_panic` explícito.
  - *Alternativa descartada:* Severidade `error` de saída. Descartada porque o ticket pede `warn` (promovível) — a regra nasce como sinal, não como bloqueio.

## 4. Comportamento Esperado
| Caso | Resultado |
|---|---|
| Fixture com arquivo em `docs/specs/` | GOSPLAN-005 falha (`ERR_EPHEMERAL_SPECS_FORBIDDEN`) |
| Fixture sem `docs/specs/` ou com a pasta vazia | GOSPLAN-005 passa |
| `count_lines("a\nb\nc")` | 3 (string) |
| `count_lines('Cargo.toml')` | linhas do arquivo (inalterado) |
| Commit ph9 no HEAD com laudo curto | GOSPLAN-003 falha (`ERR_PHASE9_BODY_TOO_SHORT`) |
| Commit ph9 no HEAD com laudo completo (15+ linhas, 4 seções) | GOSPLAN-003 passa |
| Commit ph9 antigo com laudo incompleto sob commits novos | GOSPLAN-012 falha nomeando o hash |
| Histórico só com laudos completos | GOSPLAN-012 passa |
| Arquivo `.rs` com teste sem asserção | KOLLONTAI-019 `warn` (`ERR_TEST_WITHOUT_ASSERTION`) |
| Arquivo `.rs` com testes afirmativos/`should_panic` | KOLLONTAI-019 passa |

## 5. Testes do Avaliador
Fixtures em diretórios temporários: catálogos-fixture montados a partir das definições reais das regras no catálogo do repositório (sem cópia de script no teste) e, para as regras de commit, repositórios git temporários criados com `git init`/`git commit` contendo os cabeçalhos e corpos sob teste.
