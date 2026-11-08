# Arquitetura da Engine Lunokhod (`lk`)

## 1. Visão Geral

O **Lunokhod** (`lk`) é o motor de execução Lua isolado responsável pela avaliação de conformidade arquitetural e normas GOST.
Ele fornece um ambiente hermético construído sobre `mlua`, expondo primitivos de sistema, git e serialização via tabela global `gost.*`.

## 2. Primitivos `gost.*`

- `gost.file_exists(path: string) -> boolean`
- `gost.is_dir(path: string) -> boolean`
- `gost.read_file(path: string) -> string | nil`
- `gost.count_lines(path: string) -> integer`
- `gost.list_files(dir?: string) -> table`
- `gost.git_branch() -> string | nil`
- `gost.git_commits(limit?: integer) -> table`
- `gost.parse_toml(content: string) -> table | nil`
- `gost.parse_json(content: string) -> table | nil`

## 3. Avaliação de Regras (`rules.toml`)

O motor executa regras declaradas em `rules.toml` e localizações em `locales/*.toml`, retornando o veredito de auditoria (`Pass`, `Fail`, `Warn`, `Skip`).
