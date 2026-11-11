use std::path::Path;

#[test]
fn test_cli_subcommands() {
    let root = Path::new(".");
    let res = lunokhod::cli::run_eval(root, "return 40 + 2");
    assert_eq!(res.expect("eval deve executar com sucesso"), "42");

    let syntax_check = lunokhod::cli::run_test(root);
    assert!(
        syntax_check.is_ok(),
        "run_test deve retornar ok para sintaxe valida"
    );
}

#[test]
fn test_cli_check_execution_and_strict_flag() {
    let root = Path::new(".");
    // Invocação padrão de check sem escopo deve completar retornando código 0 ou 1
    let exit_code = lunokhod::cli::run_check(root, "pt-br", None, false, false);
    assert!(exit_code == 0 || exit_code == 1);

    // Invocação com json_output = true
    let json_code = lunokhod::cli::run_check(root, "pt-br", Some("project"), false, true);
    assert!(json_code == 0 || json_code == 1);

    // Invocação estrita com escopo project
    let strict_code = lunokhod::cli::run_check(root, "en-us", Some("project"), true, false);
    assert!(strict_code == 0 || strict_code == 1);
}
