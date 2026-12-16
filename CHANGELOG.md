# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.4] - 2026-12-15

### Documentation
- **ci:** contrato permanente da CI dividida e do espelho no GitHub (ref #21 - ph3)

### Testing
- **ci:** exige workflow do GitHub equivalente aos checks canonicos, sem segredos nem publish (ref #21 - ph4)

### Maintenance
- **github:** workflow do GitHub Actions so com checks, equivalente ao job test canonico (ref #21 - ph5)

## [0.1.3] - 2026-12-07

### Testing
- **ci:** require Gambi Cargo registry in CI (ref #17 - ph4)

### Maintenance
- use Gambi Cargo registry in CI (closes #17 - ph9)
- **publish:** use Gambi Cargo registry in CI (ref #17 - ph5)

## [Unreleased]

### Fixed
- **gosplan:** GOSPLAN-001 isenta commits `chore`, `ci` e `build` da referência a ticket, conforme a exceção formalizada na norma (closes #18)

### Added
- **waiver:** nova regra GOST-006 (`WAIVER-TICKET-REFERENCE-REQUIRED`): waiver em `custom_rules.json` ou via diretiva inline sem referência a ticket e motivo é inexistente, conforme o §14.2 da SPEC (closes #23)
- **validators:** lote inicial de validadores — testes da GOSPLAN-005 (spec efêmera), nova GOSPLAN-012 (laudo da ph9 em todo o histórico) e nova KOLLONTAI-019 (teste Rust sem asserção, `warn`); `gost.count_lines` ganha semântica dupla (arquivo ou string), corrigindo a medição de laudos da GOSPLAN-003 (closes #19)
- **hygiene:** validadores de higiene de tickets sobre o registro sincronizado pelo Gossnab — GOSPLAN-013 (critério de aceite ausente), GOSPLAN-014 (agregador sem lista viva) e GOSPLAN-015 (dependência citada sem declaração formal), todos em `warn` (closes #25)
- **ci:** GOSPLAN-009 passa a aceitar o `ci.yml` nos dois caminhos — canônico `.forgejo/workflows` ou formato em dois arquivos com checks isolados no `.github/workflows` (guarda de `server_url`, sem segredos, sem publish, sem registro interno); arquivo do GitHub sem a guarda segue inválido, com erros nomeados (closes #24)
- **history:** nova regra GOSPLAN-016 (`RED-PROOF-RECORD-HISTORY`): confere no histórico o registro da prova de vermelho do cccp — trailer `Red-Proof:` do commit de fase 4 bem-formado, `pre` casando com o pai real e fase 5 posterior do mesmo ticket; o motor passa a expor `parents` em `gost.git_commits` (closes #20)

### Chore
- **ci:** migrar `publish-crate` para o Cargo Registry canônico do Gambi (`gambi.2lp.in`) (closes #17)

## [0.1.2] - 2026-12-07

### Testing
- **gost:** add GOST v3 migration check test (ref #16 - ph4)

### Maintenance
- migrate lunokhod to GOST v3 (closes #16 - ph9)
- **gost:** migrate lunokhod to GOST v3 Lilya (ref #16 - ph5)

## [Unreleased]

### Chore
- **gost:** migrar lunokhod para GOST v3 (Lilya 2.3.0), renomear workflow para ci.yml e atingir 100% de conformidade (closes #16)

## [0.1.1] - 2026-12-06

### Testing
- **ci:** add workflow runner validation test (ref #15 - ph4)

### Maintenance
- fix lunokhod CI workflow runner (closes #15 - ph9)
- **workflow:** use ubuntu-latest and drop ci.yml (ref #15 - ph5)

## [Unreleased]

### Chore
- **ci:** unificar workflow em ubuntu-latest e remover ci.yml quebrado (closes #15)

## [0.1.0] - 2026-12-06

### Features
- consolidar lunokhod check oficial (closes #13 - ph9)
- suporte a tier e ordenacao hierarquica (closes #12 - ph9)
- aprovacao do quality gate e formatacao (ref #12 - ph7)
- testes de mutacao de desempate de tier (ref #12 - ph6)
- implementar tier hierarquico em RuleDefinition (ref #12 - ph5)
- red test ordenacao de regras por tier (ref #12 - ph4)
- especificacao de ordenacao hierarquica por tier (ref #12 - ph3)
- **engine:** implementar rules.* e vereditos em ingles (ref #11 - ph5)
- suportar catalogo .rules/ e git_remotes (closes #10 - ph9)
- **engine:** implementar .rules/ e gost.git_remotes (ref #10 - ph5)
- suporte post-build e primitivos de artefato (closes #9 - ph9)
- testes de mutacao para exec_artifact (ref #9 - ph6)
- implementar primitivos post-build e flag scope (ref #9 - ph5)
- testes para primitivos post-build (ref #9 - ph4)
- especificar post-build e primitivos de artefato (ref #9 - ph3)
- filtragem de regras por escopo (closes #7 - ph9)
- implementar evaluate_lua_rules_for_scope (ref #7 - ph5)
- adicionar teste para filtragem por escopo (ref #7 - ph4)
- documentar avaliacao de regras por escopo (ref #7 - ph3)
- utilitario lunokhod e atalho lk com subcomandos (closes #4 - ph9)
- implementar binarios lunokhod e lk (ref #4 - ph5)
- adicionar testes para comandos cli e atalho lk (ref #4 - ph4)
- especificar interface de linha de comando lk (ref #4 - ph3)
- exportar bibliotecas binarias e header c-abi (closes #3 - ph9)
- exportar cdylib staticlib e c-abi header (ref #3 - ph5)
- adicionar testes para ffi e header c-abi (ref #3 - ph4)
- especificar interface ffi e c-abi header (ref #3 - ph3)
- engine lua com sandbox mlua e primitivos gost (closes #2 - ph9)
- implementar engine lua e primitivos gost (ref #2 - ph5)
- adicionar testes para motor lua e primitivos (ref #2 - ph4)
- especificar motor lua e primitivos gost (ref #2 - ph3)

### Bug Fixes
- priorizar .gost sobre .rules no motor (closes #14 - ph9)
- **engine:** priorizar .gost sobre .rules no motor (ref #14 - ph5)
- alinhar mensagens de erro e skip (closes #8 - ph9)
- alinhar mensagens de erro e skip (ref #8 - ph5)
- especificar paridade de mensagens gost (ref #8 - ph3)

### Refactoring
- padronizar mensagens em ingles e rules.* (closes #11 - ph9)

### Documentation
- **engine:** especificar namespace rules.* e ingles (ref #11 - ph3)
- **engine:** especificar .rules/ e git_remotes (ref #10 - ph3)

### Testing
- **engine:** testes red de precedencia .gost (ref #14 - ph4)
- **engine:** validar paridade estrita rules.* e gost.* (ref #11 - ph7)
- **engine:** testar rules.* e vereditos em ingles (ref #11 - ph4)
- **engine:** validar precedencia e mutantes de remotes (ref #10 - ph7)
- **engine:** adicionar testes para .rules/ e remotes (ref #10 - ph4)

### Maintenance
- **engine:** formatacao e quality gate aprovados (ref #11 - ph8)
- **engine:** clippy e quality gate aprovados (ref #10 - ph8)
- publicacao de crate e artefatos na banca (closes #6 - ph9)
- **publish:** implementar esteira ci publish (ref #6 - ph5)
- **publish:** adicionar testes para esteira (ref #6 - ph4)
- **publish:** especificar esteira de publicacao (ref #6 - ph3)
- conteinerizar lunokhod com dockerfile e compose (closes #5 - ph9)
- conteinerizar lunokhod e compose (ref #5 - ph5)
- adicionar testes para docker e compose (ref #5 - ph4)
- especificar conteinerizacao do lunokhod (ref #5 - ph3)
- constituir anatomia inicial e genesis (closes #1 - ph9)

## [Unreleased]

### Fixed
- **engine,cli:** priorizar `.gost/rules.toml`, `.gost/locales/` e `.gost/config` (`DISABLED_RULES`) sobre `.rules/` legado na resolucao de regras e `lunokhod check` (closes #14)

### Added
- **cli:** consolidar `lunokhod check` com flags `--strict` e `--json` para conformidade oficial (closes #13)

### Changed
- **engine:** padronizar mensagens padrao em ingles e introduzir namespace rules.* (closes #11)

### Added
- **engine:** suportar catalogo .rules/ (RULES.toml e rules.toml) e primitivo gost.git_remotes (closes #10)
- **engine:** suportar escopo post-build e primitivos target_binary e exec_artifact (closes #9)

### Fixed
- **engine:** alinhar mensagens de erro e skip para paridade com auditoria gost (closes #8)

### Added
- **engine:** suportar filtragem de regras por escopo canonico (closes #7)

- **ci:** publicar crate em crates.2lp.in e artefatos compilados na banca (closes #6)
- **docker:** conteinerizar lunokhod com dockerfile multi-stage e compose (closes #5)
- **cli:** implementar utilitario lunokhod e atalho lk (closes #4)
- **ffi:** exportar bibliotecas binarias cdylib e staticlib com c-abi header (closes #3)
- **core:** implementar biblioteca lunokhod com sandbox mlua e primitivos gost.* (closes #2)
- Inicialização do repositório em conformidade com o padrão GOST.
