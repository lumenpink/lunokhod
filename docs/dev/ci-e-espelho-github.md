# CI e espelho no GitHub

Contrato permanente de como a CI do lunokhod se divide entre as duas forjas.

## Canônica

A forja canônica é a Gambi (`gambi.2lp.in/lumen/lunokhod`): tickets, PRs,
ciclo cccp e releases nascem e fecham lá. O GitHub
(`github.com/lumenpink/lunokhod`) é espelho público (vitrine) e runner
externo de checks, alimentado por push mirror da Gambi.

A virada de canônica pro GitHub é decisão separada, fora deste contrato:
enquanto ela não for tomada, issues e PRs vivem na Gambi.

## Workflows

- `.forgejo/workflows/ci.yml` — workflow canônico da Gambi. Roda o job de
  checks (`fmt`, `clippy`, `test`) e, em tag `v*`, os jobs de publicação
  (`publish-crate` pro registro Cargo da Gambi e `publish-banca`). Não mover
  nem separar: os testes de conformidade
  (`tests/ci_workflow_test.rs`, `tests/publish_conformance_test.rs`)
  exigem este arquivo, neste caminho, com os dois conjuntos de jobs.
- `.github/workflows/ci.yml` — espelho de checks pro GitHub Actions. Contém
  **somente** o job de checks, equivalente ao da Gambi, sem segredos e sem
  nenhum job de publicação (publicar exige token interno da Gambi e continua
  rodando só na Gambi). O job tem a guarda
  `if: github.server_url == 'https://github.com'`: se a Forgejo ler este
  arquivo pelo fallback, o job é pulado sem custo.

## Regra de sincronia

Quem muda o job de checks muda os dois arquivos no mesmo ciclo, mantendo
comandos e ordem idênticos. O teste `tests/github_workflow_test.rs` trava a
equivalência e a ausência de segredos/publicação no workflow do GitHub.
