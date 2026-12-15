//! Testes do lote inicial de validadores (lunokhod#19):
//! - GOSPLAN-005 efetiva (spec efêmera em docs/specs/);
//! - laudo completo da ph9: GOSPLAN-003 (commit-msg) e GOSPLAN-012 (git-history);
//! - KOLLONTAI-019: teste Rust sem asserção (warn);
//! - semântica dupla de `gost.count_lines` (arquivo existente ou string).
//!
//! Os catálogos-fixture são montados a partir das definições reais das
//! regras no catálogo do repositório — nenhuma cópia de script mora aqui.

use lunokhod::{create_lua_environment, evaluate_lua_rules_for_scope, load_rules_from_repo};
use lunokhod::{AuditCheck, CheckStatus};
use std::path::{Path, PathBuf};
use std::process::Command;

fn temp_fixture(tag: &str) -> PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("lunokhod_lote_{}_{}", tag, nonce));
    std::fs::create_dir_all(dir.join(".gost")).unwrap();
    dir
}

/// Instala no fixture as definições reais das regras pedidas, lidas do
/// catálogo do repositório.
fn install_rules(dir: &Path, codes: &[&str]) {
    let rules = load_rules_from_repo(Path::new(env!("CARGO_MANIFEST_DIR")));
    let mut content = String::new();
    for code in codes {
        let rule = rules
            .get(*code)
            .unwrap_or_else(|| panic!("catálogo do repositório deve conter a regra {}", code));
        content.push_str(&format!("[rules.{}]\n", code));
        if let Some(tier) = rule.tier {
            content.push_str(&format!("tier = {}\n", tier));
        }
        content.push_str(&format!("name = {:?}\n", rule.name));
        content.push_str(&format!("description = {:?}\n", rule.description));
        content.push_str(&format!("severity = {:?}\n", rule.severity));
        content.push_str(&format!("scope = {:?}\n", rule.scope));
        content.push_str(&format!("script = '''\n{}'''\n", rule.script));
        content.push_str(&format!("\n[rules.{}.messages]\n", code));
        for (k, v) in &rule.messages {
            content.push_str(&format!("{} = {:?}\n", k, v));
        }
        content.push('\n');
    }
    std::fs::write(dir.join(".gost").join("rules.toml"), content).unwrap();
}

fn evaluate_one(dir: &Path, scope: &str, code: &str) -> AuditCheck {
    let checks = evaluate_lua_rules_for_scope(dir, &[], "en", Some(scope));
    checks
        .into_iter()
        .find(|c| c.code == code)
        .unwrap_or_else(|| panic!("a avaliação deve produzir o veredito de {}", code))
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .expect("git deve estar disponível para os fixtures");
    assert!(
        out.status.success(),
        "git {:?} falhou: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn git_init(dir: &Path) {
    git(dir, &["init", "-q", "-b", "main"]);
}

fn git_commit(dir: &Path, header: &str, body: &str) -> String {
    git(
        dir,
        &[
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "user.name=Fixture",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "--allow-empty",
            "-q",
            "-m",
            header,
            "-m",
            body,
        ],
    );
    git(dir, &["rev-parse", "HEAD"])
}

const LAUDO_COMPLETO: &str = "[Resumo]:\nresumo da entrega em detalhe\nlinha de contexto um\nlinha de contexto dois\n[Solucao]:\ndescricao da solucao aplicada\narquivo alterado um\narquivo alterado dois\n[Decisoes Recusadas]:\nalternativa descartada um\nalternativa descartada dois\n[Validacao]:\ntestes executados e verdes\nfmt e clippy limpos\ncriterio de aceite conferido";

const LAUDO_SEM_UMA_SECAO: &str = "[Resumo]:\nresumo da entrega em detalhe\nlinha de contexto um\nlinha de contexto dois\nlinha de contexto tres\n[Solucao]:\ndescricao da solucao aplicada\narquivo alterado um\narquivo alterado dois\narquivo alterado tres\n[Decisoes Recusadas]:\nalternativa descartada um\nalternativa descartada dois\nalternativa descartada tres\nlinha final sem a secao de validacao\nmais uma linha de enchimento";

// ---------- gost.count_lines: semântica dupla ----------

#[test]
fn test_count_lines_counts_string_content() {
    let dir = temp_fixture("countstr");
    let lua = create_lua_environment(&dir).expect("ambiente Lua");
    let n: usize = lua
        .load("return gost.count_lines('linha1\\nlinha2\\nlinha3')")
        .eval()
        .unwrap();
    assert_eq!(n, 3, "count_lines deve contar as linhas da string");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_count_lines_counts_existing_file() {
    let dir = temp_fixture("countfile");
    std::fs::write(dir.join("notas.txt"), "um\ndois\n").unwrap();
    let lua = create_lua_environment(&dir).expect("ambiente Lua");
    let n: usize = lua
        .load("return gost.count_lines('notas.txt')")
        .eval()
        .unwrap();
    assert_eq!(n, 2, "count_lines deve contar as linhas do arquivo");
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------- GOSPLAN-005: spec efêmera ----------

#[test]
fn test_gosplan005_fails_with_ephemeral_spec() {
    let dir = temp_fixture("specfail");
    install_rules(&dir, &["GOSPLAN-005"]);
    std::fs::create_dir_all(dir.join("docs").join("specs")).unwrap();
    std::fs::write(
        dir.join("docs").join("specs").join("99-rascunho.md"),
        "spec",
    )
    .unwrap();
    let check = evaluate_one(&dir, "project", "GOSPLAN-005");
    assert_eq!(check.status, CheckStatus::Fail);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_gosplan005_passes_without_ephemeral_spec() {
    let dir = temp_fixture("specok");
    install_rules(&dir, &["GOSPLAN-005"]);
    std::fs::create_dir_all(dir.join("docs").join("specs")).unwrap();
    let check = evaluate_one(&dir, "project", "GOSPLAN-005");
    assert_eq!(check.status, CheckStatus::Pass);
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------- GOSPLAN-003: laudo no commit mais recente ----------

#[test]
fn test_gosplan003_fails_short_phase9_report() {
    let dir = temp_fixture("laudocurto");
    install_rules(&dir, &["GOSPLAN-003"]);
    git_init(&dir);
    git_commit(&dir, "feat: entrega (closes #19 - ph9)", "laudo curto");
    let check = evaluate_one(&dir, "commit-msg", "GOSPLAN-003");
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(
        check.detail.contains("too short"),
        "deve apontar o mínimo de linhas: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_gosplan003_passes_complete_phase9_report() {
    let dir = temp_fixture("laudook");
    install_rules(&dir, &["GOSPLAN-003"]);
    git_init(&dir);
    git_commit(&dir, "feat: entrega (closes #19 - ph9)", LAUDO_COMPLETO);
    let check = evaluate_one(&dir, "commit-msg", "GOSPLAN-003");
    assert_eq!(
        check.status,
        CheckStatus::Pass,
        "laudo completo deve passar: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_gosplan003_ignores_non_phase9_commit() {
    let dir = temp_fixture("laudoignore");
    install_rules(&dir, &["GOSPLAN-003"]);
    git_init(&dir);
    git_commit(
        &dir,
        "feat: passo intermediario (ref #19 - ph5)",
        "corpo qualquer",
    );
    let check = evaluate_one(&dir, "commit-msg", "GOSPLAN-003");
    assert_eq!(check.status, CheckStatus::Pass);
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------- GOSPLAN-012: laudo em todo o histórico ----------

#[test]
fn test_gosplan012_fails_buried_incomplete_phase9() {
    let dir = temp_fixture("histbad");
    install_rules(&dir, &["GOSPLAN-012"]);
    git_init(&dir);
    let bad_sha = git_commit(&dir, "fix: entrega antiga (closes #7 - ph9)", "laudo curto");
    git_commit(
        &dir,
        "feat: trabalho posterior (ref #19 - ph5)",
        "corpo qualquer",
    );
    let check = evaluate_one(&dir, "git-history", "GOSPLAN-012");
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(
        check.detail.contains(&bad_sha),
        "o erro deve nomear o commit infrator {}: {}",
        bad_sha,
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_gosplan012_passes_with_complete_history() {
    let dir = temp_fixture("histok");
    install_rules(&dir, &["GOSPLAN-012"]);
    git_init(&dir);
    git_commit(&dir, "feat: entrega (closes #19 - ph9)", LAUDO_COMPLETO);
    git_commit(
        &dir,
        "feat: trabalho posterior (ref #19 - ph5)",
        "corpo qualquer",
    );
    let check = evaluate_one(&dir, "git-history", "GOSPLAN-012");
    assert_eq!(
        check.status,
        CheckStatus::Pass,
        "histórico íntegro deve passar: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------- KOLLONTAI-019: teste sem asserção ----------

#[test]
fn test_kollontai019_warns_test_without_assertion() {
    let dir = temp_fixture("noassert");
    install_rules(&dir, &["KOLLONTAI-019"]);
    std::fs::create_dir_all(dir.join("tests")).unwrap();
    std::fs::write(
        dir.join("tests").join("amostra_test.rs"),
        "#[test]\nfn test_apenas_executa() {\n    let soma = 1 + 1;\n    let _ = soma;\n}\n",
    )
    .unwrap();
    let check = evaluate_one(&dir, "project", "KOLLONTAI-019");
    assert_eq!(check.status, CheckStatus::Warn);
    assert!(
        check.detail.contains("amostra_test.rs"),
        "o aviso deve nomear o arquivo: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_kollontai019_passes_test_with_assertion() {
    let dir = temp_fixture("withassert");
    install_rules(&dir, &["KOLLONTAI-019"]);
    std::fs::create_dir_all(dir.join("tests")).unwrap();
    std::fs::write(
        dir.join("tests").join("amostra_test.rs"),
        "#[test]\nfn test_soma() {\n    assert_eq!(1 + 1, 2);\n}\n",
    )
    .unwrap();
    let check = evaluate_one(&dir, "project", "KOLLONTAI-019");
    assert_eq!(check.status, CheckStatus::Pass);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_mutation_count_lines_empty_and_trailing_newline() {
    let dir = temp_fixture("countedge");
    let lua = create_lua_environment(&dir).expect("ambiente Lua");
    let zero: usize = lua.load("return gost.count_lines('')").eval().unwrap();
    assert_eq!(zero, 0, "string vazia tem zero linhas");
    let two: usize = lua
        .load("return gost.count_lines('a\\nb\\n')")
        .eval()
        .unwrap();
    assert_eq!(two, 2, "newline final não cria linha fantasma");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_mutation_gosplan005_fails_spec_in_subdirectory() {
    let dir = temp_fixture("specsub");
    install_rules(&dir, &["GOSPLAN-005"]);
    std::fs::create_dir_all(dir.join("docs").join("specs").join("rascunhos")).unwrap();
    std::fs::write(
        dir.join("docs")
            .join("specs")
            .join("rascunhos")
            .join("nota.md"),
        "spec",
    )
    .unwrap();
    let check = evaluate_one(&dir, "project", "GOSPLAN-005");
    assert_eq!(
        check.status,
        CheckStatus::Fail,
        "spec efêmera em subpasta também é detectada (listagem recursiva)"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_mutation_gosplan003_fails_missing_section_with_enough_lines() {
    let dir = temp_fixture("laudosecao");
    install_rules(&dir, &["GOSPLAN-003"]);
    git_init(&dir);
    git_commit(
        &dir,
        "feat: entrega (closes #19 - ph9)",
        LAUDO_SEM_UMA_SECAO,
    );
    let check = evaluate_one(&dir, "commit-msg", "GOSPLAN-003");
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(
        check
            .detail
            .contains("missing one or more required sections"),
        "deve apontar a seção faltante: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_mutation_gosplan012_fails_missing_section_in_history() {
    let dir = temp_fixture("histsecao");
    install_rules(&dir, &["GOSPLAN-012"]);
    git_init(&dir);
    let bad_sha = git_commit(&dir, "fix: entrega (closes #7 - ph9)", LAUDO_SEM_UMA_SECAO);
    git_commit(&dir, "feat: trabalho posterior (ref #19 - ph5)", "corpo");
    let check = evaluate_one(&dir, "git-history", "GOSPLAN-012");
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(check.detail.contains(&bad_sha));
    assert!(check
        .detail
        .contains("missing one or more required sections"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_mutation_kollontai019_warns_second_test_without_assertion() {
    let dir = temp_fixture("mixedtests");
    install_rules(&dir, &["KOLLONTAI-019"]);
    std::fs::create_dir_all(dir.join("tests")).unwrap();
    std::fs::write(
        dir.join("tests").join("amostra_test.rs"),
        "#[test]\nfn test_com_assert() {\n    assert_eq!(2 + 2, 4);\n}\n\n#[test]\nfn test_sem_assert() {\n    let _ = 2 + 2;\n}\n",
    )
    .unwrap();
    let check = evaluate_one(&dir, "project", "KOLLONTAI-019");
    assert_eq!(
        check.status,
        CheckStatus::Warn,
        "o segundo teste, sem asserção, deve gerar o aviso"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_mutation_kollontai019_passes_file_without_tests() {
    let dir = temp_fixture("notests");
    install_rules(&dir, &["KOLLONTAI-019"]);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("src").join("lib.rs"),
        "pub fn soma(a: i32, b: i32) -> i32 { a + b }\n",
    )
    .unwrap();
    let check = evaluate_one(&dir, "project", "KOLLONTAI-019");
    assert_eq!(check.status, CheckStatus::Pass);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_kollontai019_passes_should_panic_test() {
    let dir = temp_fixture("shouldpanic");
    install_rules(&dir, &["KOLLONTAI-019"]);
    std::fs::create_dir_all(dir.join("tests")).unwrap();
    std::fs::write(
        dir.join("tests").join("amostra_test.rs"),
        "#[test]\n#[should_panic]\nfn test_divisao_por_zero() {\n    let _ = divide(1, 0);\n}\n",
    )
    .unwrap();
    let check = evaluate_one(&dir, "project", "KOLLONTAI-019");
    assert_eq!(
        check.status,
        CheckStatus::Pass,
        "teste should_panic afirma pela expectativa de pânico: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}
