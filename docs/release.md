# Esteira de Lançamento e Publicação (`lunokhod`)

## 1. Publicação no Registry de Crates (`crates.2lp.in`)

O crate `lunokhod` é publicado no registry privado para permitir dependência nativa em projetos Rust do ecossistema como o `cccp`:

```toml
[dependencies]
lunokhod = { version = "0.1", registry = "2lp" }
```

## 2. Artefatos FFI e Binários na Banca

A cada release consolidada, a esteira produz e assina os seguintes pacotes para a Banca (Cloudflare R2):
- `lunokhod-x86_64-unknown-linux-musl.tar.gz` (contendo `lunokhod` e `lk`)
- `liblunokhod-x86_64-unknown-linux-musl.tar.gz` (contendo `liblunokhod.so`, `liblunokhod.a` e `include/lunokhod.h`)
- Hashes `SHA256SUMS` auditados.
