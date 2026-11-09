# lunokhod

Motor de Execucao Lua, Biblioteca C-ABI e Auditoria de Regras GOST (lk)

O Lunokhod é o motor determinístico e isolado de avaliação de conformidade normativa para repositórios GOST.

## 📋 Conformidade GOST

Este projeto adota a norma **[GOST](https://gost.2lp.in)** (Gosplan Standard for Technical Software).
- **Versão GOST:** `2.0.0`
- **Linguagens declaradas:** `rust`
- **Licença:** `GPL-3.0`

## 🚀 Como Iniciar

```bash
# Clonar o repositório
git clone <url-do-repositorio>
cd lunokhod

# Verificar conformidade por escopo
lk check
```

## 🐳 Conteinerização

O Lunokhod é distribuído em imagem OCI padronizada executando sob usuário sem privilégios (`1000:1000`):

```bash
docker compose run --rm lunokhod check
```

## 📄 Licença

Distribuído sob a licença [GPL-3.0](./LICENSE).
