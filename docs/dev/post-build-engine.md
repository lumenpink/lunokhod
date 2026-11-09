# Especificação do Escopo post-build e Primitivos de Artefato em Lunokhod

## 1. Escopo `post-build`
O Lunokhod estende o suporte a filtragem por escopo para incluir `post-build`:
- `evaluate_lua_rules_for_scope(root, disabled, lang, Some("post-build"))` seleciona regras declaradas com `scope = "post-build"`.
- O CLI `lk check --scope post-build` permite disparar auditorias focadas exclusivamente em artefatos pós-compilação.

## 2. Primitivos Canônicos no Namespace `gost`
1. `gost.target_binary()`:
   Retorna o caminho relativo ou absoluto para o binário principal gerado pelo repositório (`target/debug/<bin>` ou `target/release/<bin>` ou variável `GOST_TARGET_BINARY`).
2. `gost.exec_artifact(bin_path, args, timeout_ms)`:
   Executa o artefato com argumentos especificados sob limite estrito de tempo (`timeout_ms`, default 3000ms), capturando status de saída, stdout, stderr e sinais de terminação (ex.: `SIGSEGV` / sinal 11).
