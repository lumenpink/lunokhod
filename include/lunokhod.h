#ifndef LUNOKHOD_H
#define LUNOKHOD_H

#ifdef __cplusplus
extern "C" {
#endif

/**
 * Retorna a versão SemVer da engine Lunokhod.
 */
const char* lunokhod_version(void);

/**
 * Avalia um script Lua com acesso aos primitivos gost.*
 * Retorna:
 *  1  se o script retornou true
 *  0  se o script retornou false
 * -1  em caso de erro de execução ou parsing
 */
int lunokhod_eval_script(const char* root_path, const char* script);

/**
 * Executa a auditoria completa de rules.toml no diretório root.
 * Retorna string JSON contendo o array de AuditCheck.
 * O chamador deve liberar a memória com lunokhod_free_string.
 */
char* lunokhod_audit_json(const char* root_path, const char* lang);

/**
 * Libera a memória de uma string alocada pelo Lunokhod.
 */
void lunokhod_free_string(char* s);

#ifdef __cplusplus
}
#endif

#endif /* LUNOKHOD_H */
