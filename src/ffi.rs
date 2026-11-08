use crate::engine::{create_lua_environment, evaluate_lua_rules};
use mlua::Value;
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use std::path::Path;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[no_mangle]
pub extern "C" fn lunokhod_version() -> *const c_char {
    static VERSION_C: std::sync::OnceLock<CString> = std::sync::OnceLock::new();
    VERSION_C
        .get_or_init(|| CString::new(VERSION).unwrap())
        .as_ptr()
}

/// Avalia script Lua em ambiente isolado.
///
/// # Safety
/// Os ponteiros `root_path` e `script` devem ser nulos ou apontar para strings C válidas terminadas em null.
#[no_mangle]
pub unsafe extern "C" fn lunokhod_eval_script(
    root_path: *const c_char,
    script: *const c_char,
) -> c_int {
    if root_path.is_null() || script.is_null() {
        return -1;
    }
    let root_str = match CStr::from_ptr(root_path).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };
    let script_str = match CStr::from_ptr(script).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    let lua = match create_lua_environment(Path::new(root_str)) {
        Ok(l) => l,
        Err(_) => return -1,
    };

    match lua.load(script_str).eval::<Value>() {
        Ok(Value::Boolean(true)) => 1,
        Ok(Value::Boolean(false)) => 0,
        _ => -1,
    }
}

/// Executa auditoria e retorna string JSON alocada na heap.
///
/// # Safety
/// O ponteiro `root_path` deve apontar para uma string C válida terminada em null.
/// `lang` pode ser nulo ou apontar para uma string C válida.
/// A string de retorno deve ser liberada com `lunokhod_free_string`.
#[no_mangle]
pub unsafe extern "C" fn lunokhod_audit_json(
    root_path: *const c_char,
    lang: *const c_char,
) -> *mut c_char {
    if root_path.is_null() {
        return std::ptr::null_mut();
    }
    let root_str = match CStr::from_ptr(root_path).to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    let lang_str = if lang.is_null() {
        "pt-br"
    } else {
        CStr::from_ptr(lang).to_str().unwrap_or("pt-br")
    };

    let checks = evaluate_lua_rules(Path::new(root_str), &[], lang_str);
    match serde_json::to_string(&checks) {
        Ok(json_str) => match CString::new(json_str) {
            Ok(c_str) => c_str.into_raw(),
            Err(_) => std::ptr::null_mut(),
        },
        Err(_) => std::ptr::null_mut(),
    }
}

/// Libera memória alocada para string C.
///
/// # Safety
/// O ponteiro `s` deve ter sido retornado previamente por uma função desta biblioteca
/// ou ser nulo.
#[no_mangle]
pub unsafe extern "C" fn lunokhod_free_string(s: *mut c_char) {
    if !s.is_null() {
        let _ = CString::from_raw(s);
    }
}
