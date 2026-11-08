# Interface de Linha de Comando Lunokhod (`lk`)

O utilitário `lunokhod` e seu atalho ergonômico `lk` permitem a auditoria, verificação e execução de scripts de regras GOST a partir do terminal.

## 1. Comandos Disponíveis

```bash
# Executa a auditoria de regras no repositório corrente
lk check

# Valida a sintaxe e carregamento de rules.toml
lk test

# Executa uma expressão ou script isolado com primitivos gost.*
lk eval "return gost.file_exists('Cargo.toml')"
```

## 2. Códigos de Retorno

- `0`: Todas as regras passaram ou foram ignoradas.
- `1`: Uma ou mais regras com severidade `error` falharam, ou erro de sintaxe.
