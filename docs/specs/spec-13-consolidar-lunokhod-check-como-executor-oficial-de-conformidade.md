# Especificação Técnica: Consolidar Lunokhod Check como Executor Oficial de Conformidade (Ticket #13)

## 1. Contexto e Motivação
Na nova arquitetura do ecossistema GOST, o `lunokhod` é o motor oficial e executor soberano de avaliação de regras declarativas (`.rules/rules.toml`). Para que o orquestrador de desenvolvimento local (`cccp`) e as esteiras de integração contínua possam delegar a auditoria sem acoplamento a bibliotecas C/Lua embutidas, a interface de linha de comando (`lunokhod check`) precisava oferecer:
- Suporte a modo estrito (`--strict`), onde avisos (`WARN`) são tratados como falha para bloqueio de gates.
- Suporte a saída estruturada (`--json`), viabilizando consumo programático e relatórios de auditoria automatizados.
- Códigos de saída semânticos (0 para aprovação, 1 para falha).

## 2. Decisões Arquiteturais e Alternativas Descartadas (Para a Natasha)
- **Extensão da CLI com `--strict` e `--json`:**
  - *Decisão:* Adicionar as flags diretamente ao subcomando `Check` em `src/cli.rs`, permitindo invocações como `lunokhod check --strict --lang en-us --scope pre-push`.
  - *Alternativa descartada:* Manter a lógica de modo estrito apenas como uma validação no chamador (ex.: no `cccp`). Descartada porque o próprio `lunokhod` deve ser autossuficiente e capaz de atuar isoladamente em pipelines e pré-commit hooks sem depender do `cccp`.
  - *Alternativa descartada:* Criar comandos separados `lunokhod strict-check`. Descartada para evitar proliferação de comandos e manter a CLI limpa e ortogonal.

## 3. Resultados da Execução
- Suporte completo às flags `--strict` e `--json` em `lunokhod check`.
- Retorno determinístico de `exit code 1` sob advertências quando `--strict` estiver ativo.
- Testes automatizados cobrindo a invocação padrão, estrita e serializada em `tests/cli_test.rs`.
