use std::ffi::{CStr, CString};
use std::fs;

#[test]
fn test_c_header_exists_and_valid() {
    let header = fs::read_to_string("include/lunokhod.h").expect("include/lunokhod.h deve existir");
    assert!(
        header.contains("lunokhod_version"),
        "Header deve declarar lunokhod_version"
    );
    assert!(
        header.contains("lunokhod_eval_script"),
        "Header deve declarar lunokhod_eval_script"
    );
    assert!(
        header.contains("lunokhod_audit_json"),
        "Header deve declarar lunokhod_audit_json"
    );
    assert!(
        header.contains("lunokhod_free_string"),
        "Header deve declarar lunokhod_free_string"
    );
}

#[test]
fn test_ffi_version_and_eval() {
    unsafe {
        let ver_ptr = lunokhod::ffi::lunokhod_version();
        assert!(!ver_ptr.is_null());
        let ver_str = CStr::from_ptr(ver_ptr).to_str().unwrap();
        assert_eq!(
            ver_str,
            env!("CARGO_PKG_VERSION"),
            "Versão FFI deve corresponder a CARGO_PKG_VERSION"
        );

        let root_c = CString::new(".").unwrap();
        let script_c = CString::new("return gost.file_exists('Cargo.toml')").unwrap();
        let res = lunokhod::ffi::lunokhod_eval_script(root_c.as_ptr(), script_c.as_ptr());
        assert_eq!(res, 1, "Script deve avaliar como verdadeiro (1)");

        let bad_script_c =
            CString::new("return gost.file_exists('arquivo_inexistente_xyz')").unwrap();
        let res_bad = lunokhod::ffi::lunokhod_eval_script(root_c.as_ptr(), bad_script_c.as_ptr());
        assert_eq!(res_bad, 0, "Script deve avaliar como falso (0)");
    }
}
