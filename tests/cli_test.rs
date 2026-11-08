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
