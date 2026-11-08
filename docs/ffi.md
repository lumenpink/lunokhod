# Interface C-ABI e FFI do Lunokhod

O Lunokhod fornece vinculação universal em C-ABI para consumo em C, C++, PHP, Python, Go e Node.js.

## 1. Artefatos Binários Gerados

- `liblunokhod.so` (`cdylib`): Biblioteca compartilhada dinâmica.
- `liblunokhod.a` (`staticlib`): Biblioteca estática para embutimento direto.
- `include/lunokhod.h`: Arquivo de cabeçalho C com guardas C++.

## 2. Assinaturas C

```c
#ifndef LUNOKHOD_H
#define LUNOKHOD_H

#ifdef __cplusplus
extern "C" {
#endif

const char* lunokhod_version(void);
int lunokhod_eval_script(const char* root_path, const char* script);
char* lunokhod_audit_json(const char* root_path, const char* lang);
void lunokhod_free_string(char* s);

#ifdef __cplusplus
}
#endif

#endif
```
