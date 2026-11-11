# Especificação: Suporte ao Catálogo .rules/ e Primitivo gost.git_remotes()

## 1. Contexto e Motivação
A migração da arquitetura de normas estabelece `.rules/` como o diretório canônico e agnóstico de governança declarativa de repositórios, gerando `RULES.toml` (e permitindo `rules.toml`). O motor de execução `lunokhod` deve ser capaz de descobrir os catálogos normativos e seus pacotes de localização em `.rules/` prioritariamente, mantendo retrocompatibilidade com `.gost/` e a raiz.

Além disso, regras de integridade do Gosplan (como `GOSPLAN-011`) exigem a inspeção dos remotos Git para garantir a soberania do repositório canônico e quarentena de espelhos externos, demandando a exposição do primitivo `gost.git_remotes()`.

## 2. Decisões Arquiteturais e Alternativas Descartadas (Para a Natasha)
- **Descoberta do Manifesto de Regras (`load_rules_from_repo`):**
  - *Decisão:* Adicionar `.rules/RULES.toml` e `.rules/rules.toml` como primeiros candidatos na ordem de precedência, seguidos por `.gost/rules.toml`, `rules.toml` e `specs/rules.toml`.
  - *Alternativa descartada:* Aceitar apenas `RULES.toml` em maiúsculas. Descartada para evitar quebras por sensibilidade a caixa e permitir flexibilidade aos autores de normas.
- **Descoberta de Locales (`load_locales_from_repo`):**
  - *Decisão:* Buscar os arquivos de tradução em `.rules/locales/<lang>.toml` além de `locales/`, `.gost/locales/` e `specs/locales/`.
- **Primitivo `gost.git_remotes()`:**
  - *Decisão:* Retornar uma tabela Lua (array de 1 a N) contendo tabelas com `{ name = "...", url = "...", push_url = "..." }`, populadas via `git2::Repository::remotes()`. Se o repositório não for um git válido ou não tiver remotos, retornar tabela vazia em vez de erro de execução.
  - *Alternativa descartada:* Executar `git remote -v` via processo de shell. Descartada por overhead de processo, dependência de binário externo no path e risco de segurança.

## 3. Contrato da API Lua `gost.git_remotes()`
```lua
local remotes = gost.git_remotes()
for _, r in ipairs(remotes) do
    -- r.name: string (ex: "origin")
    -- r.url: string (ex: "https://gambi.2lp.in/lumen/repo")
    -- r.push_url: string (ex: "https://gambi.2lp.in/lumen/repo")
end
```
