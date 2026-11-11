# Especificação: Padronização em Inglês e Namespace rules.* (Ticket #11)

## 1. Contexto e Motivação
O motor de execução `lunokhod` operava com mensagens de veredito fixas em português (`"Conforme com a diretriz"`, `"Regra dispensada..."`), além de amarrar seu ambiente de sandbox ao identificador proprietário `gost.*`.

Para garantir que o motor seja universal, agnóstico e pronto para o ecossistema de internacionalização, todos os literais padrão devem adotar o inglês (`en`) e o namespace global Lua deve disponibilizar `rules.*` como padrão oficial, preservando `gost.*` como alias transparente de compatibilidade.

## 2. Decisões Arquiteturais e Alternativas Descartadas (Para a Natasha)
- **Namespace Global Lua (`rules.*` vs. `gost.*`):**
  - *Decisão:* Registrar a tabela de primitivos tanto em `rules` quanto em `gost`. Scripts novos utilizam `rules.file_exists`, `rules.git_remotes`, enquanto scripts legados continuam funcionando sem necessidade de migração forçada.
  - *Alternativa descartada:* Renomear abruptamente `gost` para `rules` removendo o anterior. Descartada pois causaria quebra em tempo de execução em todas as regras dos perfis existentes antes da atualização.
- **Vereditos Padrão em Inglês:**
  - *Decisão:* 
    - Pass: `"Conforming with guideline"`
    - Skip: `"Rule skipped by configuration (.rules/config)"`
    - Idioma padrão: `"en"`.
- **Ordem de Resolução de Locales:**
  - *Decisão:* Buscar `<lang>.toml`, seguido por `en.toml` e `pt-br.toml`.

## 3. Contratos de Execução
```lua
-- Tanto rules.* quanto gost.* apontam para os mesmos primitivos
assert(rules.file_exists == gost.file_exists)
assert(type(rules.git_remotes) == "function")
```
