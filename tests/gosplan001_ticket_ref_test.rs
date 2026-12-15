//! Testes da regra GOSPLAN-001 (TICKET-REQUIRED-BEFORE-ACTION) após a
//! isenção dos tipos chore, ci e build (lunokhod#18).
//!
//! Os testes carregam o script real da regra a partir do catálogo do
//! repositório (`.gost/rules.toml`) e substituem apenas o primitivo
//! `gost.git_commits` por um dublê que devolve o cabeçalho sob teste —
//! o script da GOSPLAN-001 só depende desse primitivo.

use lunokhod::{create_lua_environment, load_rules_from_repo};
use mlua::{MultiValue, Value};
use std::path::{Path, PathBuf};

fn gosplan001_script() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let rules = load_rules_from_repo(root);
    let rule = rules
        .get("GOSPLAN-001")
        .expect("catálogo do repositório deve conter a regra GOSPLAN-001");
    rule.script.clone()
}

/// Avalia o script real da GOSPLAN-001 contra um cabeçalho de commit.
/// Retorna (passou, código de erro quando falhou).
fn evaluate_header(header: &str) -> (bool, Option<String>) {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let temp_path: PathBuf =
        std::env::temp_dir().join(format!("lunokhod_gosplan001_{}_{}", nonce, header.len()));
    std::fs::create_dir_all(&temp_path).unwrap();

    let lua = create_lua_environment(&temp_path).expect("Deve instanciar ambiente Lua");
    lua.globals().set("TEST_HEADER", header).unwrap();
    lua.load(
        r#"
        gost.git_commits = function(limit)
            return { { header = TEST_HEADER, body = "" } }
        end
        "#,
    )
    .exec()
    .unwrap();

    let script = gosplan001_script();
    let values: MultiValue = lua.load(&script).eval().unwrap();
    let mut iter = values.into_iter();
    let passed = matches!(iter.next(), Some(Value::Boolean(true)));
    let err_code = match iter.next() {
        Some(Value::String(s)) => Some(s.to_str().unwrap().to_string()),
        _ => None,
    };

    let _ = std::fs::remove_dir_all(&temp_path);
    (passed, err_code)
}

#[test]
fn test_gosplan001_chore_without_ref_passes() {
    let (passed, _) = evaluate_header("chore: ajustar configuracao do editor");
    assert!(passed, "chore sem ref deve ser isento pela GOSPLAN-001");
}

#[test]
fn test_gosplan001_ci_without_ref_passes() {
    let (passed, _) = evaluate_header("ci: corrigir passo do workflow");
    assert!(passed, "ci sem ref deve ser isento pela GOSPLAN-001");
}

#[test]
fn test_gosplan001_build_without_ref_passes() {
    let (passed, _) = evaluate_header("build: travar versao da imagem de CI");
    assert!(passed, "build sem ref deve ser isento pela GOSPLAN-001");
}

#[test]
fn test_gosplan001_chore_with_scope_without_ref_passes() {
    let (passed, _) = evaluate_header("chore(release): v0.1.3 - registro canonico");
    assert!(
        passed,
        "chore(escopo) sem ref deve ser isento pela GOSPLAN-001"
    );
}

#[test]
fn test_gosplan001_chore_with_ref_passes() {
    let (passed, _) = evaluate_header("chore: faxina geral (ref #18)");
    assert!(passed, "chore com ref continua passando");
}

#[test]
fn test_gosplan001_feat_with_closes_passes() {
    let (passed, _) = evaluate_header("feat: nova regra (closes #18 - ph9)");
    assert!(passed, "feat com closes continua passando");
}

#[test]
fn test_gosplan001_feat_without_ref_fails_with_ticket_tag_missing() {
    let (passed, err) = evaluate_header("feat: nova regra sem ticket");
    assert!(!passed, "feat sem ref deve continuar falhando");
    assert_eq!(
        err.as_deref(),
        Some("ERR_TICKET_TAG_MISSING"),
        "feat sem ref deve falhar com ERR_TICKET_TAG_MISSING"
    );
}

#[test]
fn test_gosplan001_fix_without_ref_fails_with_ticket_tag_missing() {
    let (passed, err) = evaluate_header("fix: corrigir avaliador sem ticket");
    assert!(!passed, "fix sem ref deve continuar falhando");
    assert_eq!(err.as_deref(), Some("ERR_TICKET_TAG_MISSING"));
}

#[test]
fn test_gosplan001_mutation_similar_prefix_is_not_exempt() {
    // Mutante: isenção por prefixo parcial/substring isentaria "chorex"/"builder".
    for header in [
        "chorex: quase chore sem ticket",
        "builder: quase build sem ticket",
        "cix: quase ci sem ticket",
    ] {
        let (passed, err) = evaluate_header(header);
        assert!(!passed, "'{}' nao deve ser isento", header);
        assert_eq!(err.as_deref(), Some("ERR_TICKET_TAG_MISSING"));
    }
}

#[test]
fn test_gosplan001_mutation_type_in_scope_is_not_exempt() {
    // Mutante: isenção se o tipo isento aparece em qualquer posição do cabeçalho.
    let (passed, err) = evaluate_header("feat(chore): tipo isento so no escopo");
    assert!(!passed, "feat(chore) sem ref deve continuar falhando");
    assert_eq!(err.as_deref(), Some("ERR_TICKET_TAG_MISSING"));
}

#[test]
fn test_gosplan001_mutation_breaking_marker_keeps_exemption() {
    // O critério de prefixo (mesmo da GOSPLAN-002) cobre a forma "tipo!:".
    let (passed, _) = evaluate_header("chore!: faxina incompativel sem ticket");
    assert!(
        passed,
        "chore! sem ref deve ser isento pelo criterio de prefixo"
    );
}

#[test]
fn test_gosplan001_docs_without_ref_fails_with_ticket_tag_missing() {
    let (passed, err) = evaluate_header("docs: atualizar guia sem ticket");
    assert!(
        !passed,
        "docs sem ref deve continuar falhando (fast-track de docs exige ticket)"
    );
    assert_eq!(err.as_deref(), Some("ERR_TICKET_TAG_MISSING"));
}
