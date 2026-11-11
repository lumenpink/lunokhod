# Especificação Técnica - Ticket #12: Suporte a Tier Hierárquico e Ordenação de Regras

## 1. Contexto e Motivação
Até o momento, a execução de regras no `lunokhod` era ordenada unicamente por ordem alfabética do código da regra (`rule_keys.sort()`). Isso causava uma anomalia arquitetural: regras de maior especificidade ou de camadas inferiores podiam ser executadas antes de regras estruturais fundamentais da norma (ex.: Tier 1 de integridade de repositório e versão).

Para garantir que a auditoria reflita a hierarquia normativa da maior para a menor prioridade, este ticket introduz o conceito canônico de `tier` na definição de regras e parametriza a ordenação do motor.

## 2. Decisão Arquitetural e Rastreabilidade (Para a Natasha)

### Estrutura de Dados
* Adicionar campo `tier: Option<u32>` na struct `RuleDefinition`.
* O campo é opcional (`#[serde(default)]`), garantindo que manifestos legados sem `tier` continuem sendo válidos.

### Regra de Ordenação Canônica
A ordenação de execução deve seguir:
1. `tier` crescente: Menor valor numérico representa maior hierarquia (ex.: `tier = 1` precede `tier = 2`).
2. Se `tier` for omitido (`None`), a regra é tratada com valor padrão de baixa prioridade (`u32::MAX`).
3. Critério de desempate: Ordem alfabética ascendente do código identificador da regra (`code.to_ascii_uppercase()`).

## 3. Plano de Fases (GOST DD-TDD)
- **Fase 3**: Especificação viva registrada neste documento.
- **Fase 4**: Teste vermelho em `tests/engine_test.rs` validando que regras com `tier` menor são executadas antes de regras com `tier` maior ou nulo, independente da ordem alfabética de seus códigos.
- **Fase 5**: Implementação de `tier` em `RuleDefinition` e ajuste do algoritmo de ordenação em `evaluate_lua_rules_for_scope`.
- **Fase 7**: Testes de mutação cobrindo regras com tiers idênticos, regras sem tier explícito e caracteres mistos.
- **Fase 8**: Linters (`cargo fmt`, `cargo clippy`), testes unitários e de integração.
- **Fase 9**: Fechamento do ticket #12, merge na `main` e publicação da crate no registry Gambi.

## 4. Laudo de Validação e Quality Gate (Fase 8)
- `cargo fmt --check`: 100% aprovado.
- `cargo clippy --all-targets -- -D warnings`: 0 warnings, 0 erros.
- `cargo test`: 10 testes de engine aprovados, validando ordem `tier ASC`, fallback para regras sem tier e desempate alfabético.

## 5. Conclusão do Ciclo (Fase 9)
- **Status**: Homologado e concluído.
- **Rastreabilidade**: Natasha possui garantia de que a execução das regras avalia primeiro normas fundamentais (menor tier) e retrocompatibilidade com manifestos sem tier.


