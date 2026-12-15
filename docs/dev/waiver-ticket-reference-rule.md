# Especificação: Regra que invalida waiver sem referência a ticket

## 1. Contexto e Motivação
O §14.2 da SPEC GOST (redação normatizada em lumen/gost#60) define o waiver auditado: exceção individual que dispensa uma regra para um caso concreto, válida somente se trouxer a **referência ao ticket que aprovou a dispensa** acompanhada do **motivo**. Waiver sem referência (ou sem motivo) é inexistente: não produz efeito e a regra original aplica-se integralmente. As formas de registro são o arquivo `custom_rules.json` (campos `rule_id`, `reason` com 20+ caracteres e o ID do ticket) e a diretiva inline `gost-ignore: <RULE_ID> (ticket #<id> - <motivo>)`.

Este ticket (lunokhod#23) implementa no avaliador a regra que confere presença e formato dessas referências. Não cabe ao avaliador julgar o mérito da dispensa: havendo referência bem-formada a um ticket, o waiver é aceito; a decisão é humana e está no ticket.

## 2. Decisões Arquiteturais e Alternativas Descartadas (Para a Natasha)
- **Forma da regra:**
  - *Decisão:* Nova regra de catálogo `GOST-006` (`WAIVER-TICKET-REFERENCE-REQUIRED`, tier 1, escopo `project`), como script Lua no `.gost/rules.toml`, usando apenas primitivos existentes (`gost.file_exists`, `gost.read_file`, `gost.parse_json`, `gost.list_files`). Nenhum primitivo novo no motor.
  - *Alternativa descartada:* Validação embutida em Rust no motor. Descartada porque as regras do ecossistema são scripts de catálogo auditáveis; lógica de regra em Rust esconderia o critério do perfil.
- **Formatos aceitos de referência no `custom_rules.json`:**
  - *Decisão:* Campo de ticket como número positivo (`ticket = 23`), ou string numérica com ou sem `#` (`"23"`, `"#23"`), ou string contendo `ticket #<id>`. O arquivo pode ser um array de waivers, um objeto com a chave `waivers`, ou um objeto único com `rule_id`.
  - *Alternativa descartada:* Exigir um único formato rígido de campo. Descartada porque o §14.2 fixa o conteúdo constitutivo (referência + motivo), não um nome de campo único; o avaliador confere presença e formato da referência, sem julgar mérito.
- **Motivo também é constitutivo:**
  - *Decisão:* Entrada no `custom_rules.json` com `reason` ausente ou com menos de 20 caracteres é inválida pelo mesmo erro; diretiva inline sem o trecho `- <motivo>` após a referência é inválida.
  - *Alternativa descartada:* Conferir só o ticket. Descartada porque o §14.2 declara referência **e** motivo constitutivos do waiver.
- **Varredura de diretivas:**
  - *Decisão:* A varredura percorre os arquivos listados por `gost.list_files()`, ignorando extensões binárias conhecidas (imagens, objetos, bibliotecas, arquivos compactados, lockfiles). Diretivas em qualquer arquivo texto são conferidas, inclusive em documentação — fail-fast ruidoso é preferível a exceção silenciosa.
  - *Alternativa descartada:* Varrer só código-fonte. Descartada porque a diretiva pode morar em qualquer arquivo do repositório (configuração, docs, scripts).
- **Arquivo ilegível:**
  - *Decisão:* `custom_rules.json` presente mas não parseável é tratado como waiver não comprovado: falha com o mesmo `ERR_WAIVER_WITHOUT_TICKET_REF`, nomeando o arquivo.
  - *Alternativa descartada:* Ignorar arquivo ilegível. Descartada pelo fail-fast anti-legado (§2.3): waiver que não se consegue ler não pode valer em silêncio.

## 3. Comportamento Esperado (contrato da regra GOST-006)
| Caso | Resultado |
|---|---|
| Sem `custom_rules.json` e sem diretivas | passa |
| `custom_rules.json` com `rule_id`, `reason` (20+) e ticket | passa |
| `custom_rules.json` sem ticket | falha: `ERR_WAIVER_WITHOUT_TICKET_REF` nomeando a regra dispensada e `custom_rules.json` |
| `custom_rules.json` com ticket mas `reason` curto/ausente | falha: `ERR_WAIVER_WITHOUT_TICKET_REF` |
| Diretiva inline completa (referência + motivo) | passa |
| Diretiva inline sem referência a ticket | falha: `ERR_WAIVER_WITHOUT_TICKET_REF` nomeando a regra e o arquivo da diretiva |
| Diretiva inline com ticket mas sem motivo | falha: `ERR_WAIVER_WITHOUT_TICKET_REF` |

Mensagem: `Waiver for rule '{rule}' in file '{file}' lacks a valid ticket reference with reason; the waiver is inexistent and the rule applies in full (GOST §14.2)`.

## 4. Testes do Avaliador
Os testes extraem a definição real da GOST-006 do catálogo do repositório e a instalam em repositórios-fixture temporários com os arquivos de waiver sob teste, avaliando o escopo `project` e conferindo status e detalhe de cada caso da tabela. Os fixtures vivem apenas nos diretórios temporários dos testes; nenhum waiver é criado neste repositório.
