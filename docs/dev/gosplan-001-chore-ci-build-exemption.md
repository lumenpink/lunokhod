# Especificação: GOSPLAN-001 isenta commits chore, ci e build da referência a ticket

## 1. Contexto e Motivação
A exceção de commit direto na main foi formalizada na norma (lumen/gost#51, pacote de revisão macro lumen/gost#50): commits dos tipos `chore`, `ci` e `build`, sempre sem código de produto, não exigem ticket nem branch dedicada. O cccp já aplica essa isenção nas suas guardas (`is_chore_commit` em `ddtdd.rs`, isentando `chore`/`ci`/`build` das guardas de ticket e de branch) e a regra vizinha GOSPLAN-002 já isenta os mesmos três tipos da tag de fase. Faltava o ajuste correspondente no script da GOSPLAN-001 (`TICKET-REQUIRED-BEFORE-ACTION`, escopo `commit-msg`) avaliado pelo lunokhod: hoje o script exige `(ref #<id>)` ou `(closes #<id>)` em todo commit, sem exceção, gerando `ERR_TICKET_TAG_MISSING` para commits legítimos da exceção.

Este ticket (lunokhod#18) faz esse ajuste e cobre o comportamento com testes do avaliador.

## 2. Decisões Arquiteturais e Alternativas Descartadas (Para a Natasha)
- **Extração do tipo do commit:**
  - *Decisão:* Usar o mesmo critério da GOSPLAN-002 já vigente no catálogo: `header:match("^([a-z]+)")` — o prefixo alfabético inicial do cabeçalho convencional (`chore`, `ci`, `build`, `feat`, ...), que cobre as formas `tipo:`, `tipo(escopo):` e `tipo!:`.
  - *Alternativa descartada:* Exigir o padrão completo `tipo(escopo):` ou `tipo:`. Descartada por divergir do critério já homologado na GOSPLAN-002 e por rejeitar formas válidas como `chore!: ...`.
- **Conjunto de tipos isentos:**
  - *Decisão:* Exatamente `chore`, `ci` e `build` — os três tipos da exceção formalizada. Nenhum outro tipo é isento: `docs`, `feat`, `fix`, `refactor`, `test`, `style` e `perf` continuam exigindo referência a ticket.
  - *Alternativa descartada:* Isentar também `docs` por causa do fast-track de documentação. Descartada porque o ciclo curto de docs exige ticket (fases 1, 2, 3, 8 e 9); a exceção sem ticket é só `chore`/`ci`/`build` sem código.
- **Onde o ajuste mora:**
  - *Decisão:* Ajustar o `script` da regra GOSPLAN-001 no catálogo `.gost/rules.toml` deste repositório e cobrir com testes do avaliador que carregam o script real do catálogo (via `load_rules_from_repo`), sem duplicar o texto do script nos testes.
  - *Alternativa descartada:* Embutir uma cópia do script como fixture de teste. Descartada porque a cópia apodrece: o teste deixaria de provar o script que o avaliador realmente executa.

## 3. Comportamento Esperado (contrato da regra)
Dado o cabeçalho do commit mais recente (`gost.git_commits(1)`):

| Cabeçalho | Resultado |
|---|---|
| `chore: ...` sem ref | passa (`true`) |
| `ci: ...` sem ref | passa (`true`) |
| `build: ...` sem ref | passa (`true`) |
| `chore(escopo): ...` sem ref | passa (`true`) |
| `chore: ... (ref #18)` | passa (`true`) |
| `feat: ... (closes #18)` | passa (`true`) |
| `feat: ...` sem ref | falha: `ERR_TICKET_TAG_MISSING` |
| `fix: ...` sem ref | falha: `ERR_TICKET_TAG_MISSING` |
| `docs: ...` sem ref | falha: `ERR_TICKET_TAG_MISSING` |
| sem commits | passa (`true`) |

## 4. Testes do Avaliador
Os testes carregam a definição real da GOSPLAN-001 do catálogo do repositório, substituem apenas o primitivo `gost.git_commits` por uma função que devolve o cabeçalho sob teste (o script só depende desse primitivo) e avaliam o script, conferindo o booleano e, na falha, o código `ERR_TICKET_TAG_MISSING`.
