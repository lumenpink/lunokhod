# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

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
