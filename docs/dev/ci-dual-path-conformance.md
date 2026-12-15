# Especificação: Conformidade de CI nos dois caminhos (.forgejo e .github)

## 1. Contexto e Motivação
O desenho "checks fora, publica em casa" (lumen/gost#62) foi provado neste próprio repositório pelo piloto do lunokhod#21: o workflow canônico `.forgejo/workflows/ci.yml` segue com checks+publish na Gambi, e um segundo arquivo `.github/workflows/ci.yml` só de checks roda no GitHub Actions a partir do espelho — com a guarda `if: github.server_url == 'https://github.com'` para ser no-op se a Forgejo o ler, sem segredos, sem publish e sem registro interno.

A regra de anatomia GOSPLAN-009 (`CI-HERMETIC-PIPELINE`), porém, só conhece o primeiro formato: exige `.forgejo/workflows/ci.yml` e nada diz sobre o arquivo do GitHub. Este ticket (lunokhod#24) atualiza a GOSPLAN-009 para aceitar os dois formatos legítimos — e continuar recusando os ilegítimos.

## 2. Formatos Aceitos
1. **Só `.forgejo/workflows/ci.yml`** (checks+publish juntos) — o formato original, inalterado.
2. **`.github/workflows/ci.yml` presente** (sozinho ou ao lado do canônico), desde que seja um arquivo **só de checks isolado**:
   - contém a guarda `github.server_url == 'https://github.com'`;
   - não contém `secrets.`, `cargo publish`, `gambi.2lp.in/api/packages`, `crates.2lp.in`, `REGISTRY_TOKEN` nem `GAMBI_TOKEN` — os mesmos marcadores proibidos que a suíte do piloto (tests/github_workflow_test.rs) já fixa para este repositório.

## 3. Decisões (Para a Natasha)
- **Onde muda:** o script da GOSPLAN-009 no catálogo, mais a suíte de testes do avaliador com fixtures dos formatos. Nenhuma outra regra de anatomia é tocada: KOLLONTAI-004/005 continuam lendo o arquivo canônico quando ele existe.
  - *Alternativa descartada:* Aceitar qualquer arquivo em `.github/workflows/`. Descartada porque o desenho fixa o nome canônico `ci.yml` (unicidade canônica) e o conteúdo isolado; afrouxar além dos dois formatos é exatamente o que o critério de aceite proíbe.
- **Arquivo do GitHub sem guarda falha sempre** — mesmo com o canônico presente. A guarda é o que impede a Forgejo de executar o arquivo errado; um `.github/workflows/ci.yml` sem ela é formato inválido onde quer que esteja.
  - Erro nomeado novo: `ERR_CI_GITHUB_GUARD_MISSING`; isolamento violado: `ERR_CI_GITHUB_CHECKS_NOT_ISOLATED`; ausência dos dois caminhos segue com o erro existente `ERR_CI_WORKFLOW_MISSING`.
- **Publish continua morando na forja:** a regra não exige detectar jobs de publish no arquivo canônico — a anatomia confere presença e isolamento dos arquivos; o conteúdo do canônico é das regras vizinhas (KOLLONTAI-004/005) e da suíte do piloto.

## 4. Comportamento Esperado
| Caso | Resultado |
|---|---|
| Só `.forgejo/workflows/ci.yml` | passa |
| `.forgejo` + `.github` com guarda e isolado | passa |
| Só `.github` com guarda e isolado | passa |
| `.github` sem a guarda (com ou sem canônico) | falha: `ERR_CI_GITHUB_GUARD_MISSING` |
| `.github` com guarda mas com `secrets.`/publish/registro interno | falha: `ERR_CI_GITHUB_CHECKS_NOT_ISOLATED` |
| Nenhum dos dois arquivos | falha: `ERR_CI_WORKFLOW_MISSING` |

## 5. Testes do Avaliador
Fixtures em diretórios temporários com os arquivos de workflow sob teste e o catálogo-fixture montado da definição real da GOSPLAN-009 (sem cópia de script), cobrindo os três casos do critério de aceite e os mutantes (sem guarda com canônico presente, com segredo, nenhum arquivo).
