//! Testes da regra GOST-006 (WAIVER-TICKET-REFERENCE-REQUIRED), lunokhod#23.
//!
//! A regra implementa o §14.2 da SPEC GOST: waiver (em `custom_rules.json`
//! ou via diretiva inline) sem referência ao ticket que aprovou a dispensa,
//! acompanhada do motivo, é inexistente e a regra dispensada volta a valer.
//!
//! Os testes extraem a definição real da GOST-006 do catálogo do
//! repositório e a instalam em repositórios-fixture temporários. Nenhum
//! waiver é criado neste repositório: os fixtures vivem só nos diretórios
//! temporários. As diretivas dos fixtures são montadas por concatenação
//! para que o texto-fonte deste teste não contenha diretivas literais.

use lunokhod::{evaluate_lua_rules_for_scope, load_rules_from_repo, AuditCheck, CheckStatus};
use std::path::{Path, PathBuf};

fn temp_fixture(tag: &str) -> PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("lunokhod_waiver_{}_{}", tag, nonce));
    std::fs::create_dir_all(dir.join(".gost")).unwrap();

    let rules = load_rules_from_repo(Path::new(env!("CARGO_MANIFEST_DIR")));
    let rule = rules
        .get("GOST-006")
        .expect("catálogo do repositório deve conter a regra GOST-006");

    let mut content = String::new();
    content.push_str("[rules.GOST-006]\n");
    if let Some(tier) = rule.tier {
        content.push_str(&format!("tier = {}\n", tier));
    }
    content.push_str(&format!("name = {:?}\n", rule.name));
    content.push_str(&format!("description = {:?}\n", rule.description));
    content.push_str(&format!("severity = {:?}\n", rule.severity));
    content.push_str(&format!("scope = {:?}\n", rule.scope));
    content.push_str(&format!("script = \"\"\"\n{}\"\"\"\n", rule.script));
    content.push_str("\n[rules.GOST-006.messages]\n");
    for (k, v) in &rule.messages {
        content.push_str(&format!("{} = {:?}\n", k, v));
    }
    std::fs::write(dir.join(".gost").join("rules.toml"), content).unwrap();
    dir
}

fn evaluate_fixture(dir: &Path) -> AuditCheck {
    let checks = evaluate_lua_rules_for_scope(dir, &[], "en", Some("project"));
    checks
        .into_iter()
        .find(|c| c.code == "GOST-006")
        .expect("a avaliação deve produzir o veredito da GOST-006")
}

fn directive(body: &str) -> String {
    // Montada por partes: o fonte deste teste não carrega a diretiva literal.
    format!("{}{}", concat!("gost", "-ignore: "), body)
}

#[test]
fn test_waiver_no_waivers_passes() {
    let dir = temp_fixture("none");
    let check = evaluate_fixture(&dir);
    assert_eq!(check.status, CheckStatus::Pass);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_waiver_json_with_ticket_and_reason_passes() {
    let dir = temp_fixture("jsonok");
    std::fs::write(
        dir.join("custom_rules.json"),
        r#"[{"rule_id": "GOST-005", "reason": "fixture binary generated at build time", "ticket": 23}]"#,
    )
    .unwrap();
    let check = evaluate_fixture(&dir);
    assert_eq!(
        check.status,
        CheckStatus::Pass,
        "waiver com ticket e motivo deve passar: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_waiver_json_without_ticket_fails_naming_rule_and_file() {
    let dir = temp_fixture("jsonnoticket");
    std::fs::write(
        dir.join("custom_rules.json"),
        r#"[{"rule_id": "GOST-005", "reason": "fixture binary generated at build time"}]"#,
    )
    .unwrap();
    let check = evaluate_fixture(&dir);
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(
        check.detail.contains("GOST-005"),
        "o erro deve nomear a regra dispensada: {}",
        check.detail
    );
    assert!(
        check.detail.contains("custom_rules.json"),
        "o erro deve nomear o arquivo do waiver: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_waiver_json_with_ticket_but_short_reason_fails() {
    let dir = temp_fixture("jsonshort");
    std::fs::write(
        dir.join("custom_rules.json"),
        r#"[{"rule_id": "GOST-005", "reason": "test", "ticket": 23}]"#,
    )
    .unwrap();
    let check = evaluate_fixture(&dir);
    assert_eq!(
        check.status,
        CheckStatus::Fail,
        "motivo curto demais torna o waiver inexistente"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_waiver_inline_directive_with_ticket_and_reason_passes() {
    let dir = temp_fixture("inlineok");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let line = directive("GOST-005 (ticket #23 - waiver validator fixture data)");
    std::fs::write(dir.join("src").join("lib.rs"), format!("// {}\n", line)).unwrap();
    let check = evaluate_fixture(&dir);
    assert_eq!(
        check.status,
        CheckStatus::Pass,
        "diretiva completa deve passar: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_waiver_inline_directive_without_ticket_fails_naming_rule_and_file() {
    let dir = temp_fixture("inlinebare");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let line = directive("GOST-005");
    std::fs::write(dir.join("src").join("lib.rs"), format!("// {}\n", line)).unwrap();
    let check = evaluate_fixture(&dir);
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(
        check.detail.contains("GOST-005"),
        "o erro deve nomear a regra dispensada: {}",
        check.detail
    );
    assert!(
        check.detail.contains("lib.rs"),
        "o erro deve nomear o arquivo da diretiva: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_waiver_inline_directive_with_ticket_but_no_reason_fails() {
    let dir = temp_fixture("inlinenoreason");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let line = directive("GOST-005 (ticket #23)");
    std::fs::write(dir.join("src").join("lib.rs"), format!("// {}\n", line)).unwrap();
    let check = evaluate_fixture(&dir);
    assert_eq!(
        check.status,
        CheckStatus::Fail,
        "diretiva com ticket mas sem motivo é inexistente"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
