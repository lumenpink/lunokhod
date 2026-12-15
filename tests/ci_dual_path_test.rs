//! Testes da GOSPLAN-009 atualizada (lunokhod#24): a conformidade de CI
//! aceita o `ci.yml` no caminho canônico `.forgejo/workflows`, o formato
//! em dois arquivos (checks isolados no `.github/workflows` com a guarda
//! de `server_url` + publish no `.forgejo`) e continua recusando o
//! arquivo do GitHub sem a guarda.
//!
//! O catálogo-fixture é montado a partir da definição real da
//! GOSPLAN-009 no catálogo do repositório — nenhuma cópia de script.

use lunokhod::{evaluate_lua_rules_for_scope, load_rules_from_repo};
use lunokhod::{AuditCheck, CheckStatus};
use std::path::{Path, PathBuf};

fn temp_fixture(tag: &str) -> PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("lunokhod_cidual_{}_{}", tag, nonce));
    std::fs::create_dir_all(dir.join(".gost")).unwrap();

    let rules = load_rules_from_repo(Path::new(env!("CARGO_MANIFEST_DIR")));
    let rule = rules
        .get("GOSPLAN-009")
        .expect("catálogo do repositório deve conter a regra GOSPLAN-009");
    let mut content = String::new();
    content.push_str("[rules.GOSPLAN-009]\n");
    if let Some(tier) = rule.tier {
        content.push_str(&format!("tier = {}\n", tier));
    }
    content.push_str(&format!("name = {:?}\n", rule.name));
    content.push_str(&format!("description = {:?}\n", rule.description));
    content.push_str(&format!("severity = {:?}\n", rule.severity));
    content.push_str(&format!("scope = {:?}\n", rule.scope));
    content.push_str(&format!("script = '''\n{}'''\n", rule.script));
    content.push_str("\n[rules.GOSPLAN-009.messages]\n");
    for (k, v) in &rule.messages {
        content.push_str(&format!("{} = {:?}\n", k, v));
    }
    std::fs::write(dir.join(".gost").join("rules.toml"), content).unwrap();
    dir
}

fn write_workflow(dir: &Path, base: &str, content: &str) {
    let wf = dir.join(base).join("workflows");
    std::fs::create_dir_all(&wf).unwrap();
    std::fs::write(wf.join("ci.yml"), content).unwrap();
}

const FORGEJO_FULL: &str = "name: CI & Publish\njobs:\n  test:\n    runs-on: ubuntu-latest\n    steps:\n      - run: cargo test\n  publish:\n    steps:\n      - run: cargo publish --registry gambi\n";

const GITHUB_GUARDED: &str = "name: CI\njobs:\n  test:\n    if: github.server_url == 'https://github.com'\n    runs-on: ubuntu-latest\n    steps:\n      - run: cargo fmt --check\n      - run: cargo clippy --all-targets -- -D warnings\n      - run: cargo test\n";

const GITHUB_UNGUARDED: &str =
    "name: CI\njobs:\n  test:\n    runs-on: ubuntu-latest\n    steps:\n      - run: cargo test\n";

fn evaluate_fixture(dir: &Path) -> AuditCheck {
    let checks = evaluate_lua_rules_for_scope(dir, &[], "en", Some("project"));
    checks
        .into_iter()
        .find(|c| c.code == "GOSPLAN-009")
        .expect("a avaliação deve produzir o veredito da GOSPLAN-009")
}

#[test]
fn test_ci_forgejo_only_passes() {
    let dir = temp_fixture("forgejoonly");
    write_workflow(&dir, ".forgejo", FORGEJO_FULL);
    let check = evaluate_fixture(&dir);
    assert_eq!(
        check.status,
        CheckStatus::Pass,
        "só .forgejo (checks+publish) deve passar: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_ci_two_files_with_guard_passes() {
    let dir = temp_fixture("twofiles");
    write_workflow(&dir, ".forgejo", FORGEJO_FULL);
    write_workflow(&dir, ".github", GITHUB_GUARDED);
    let check = evaluate_fixture(&dir);
    assert_eq!(
        check.status,
        CheckStatus::Pass,
        "checks no .github com guarda + publish no .forgejo deve passar: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_ci_github_only_with_guard_passes() {
    let dir = temp_fixture("githubonly");
    write_workflow(&dir, ".github", GITHUB_GUARDED);
    let check = evaluate_fixture(&dir);
    assert_eq!(
        check.status,
        CheckStatus::Pass,
        "ci.yml no caminho .github, com guarda, deve passar: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_ci_github_without_guard_fails_named_error() {
    let dir = temp_fixture("noguard");
    write_workflow(&dir, ".github", GITHUB_UNGUARDED);
    let check = evaluate_fixture(&dir);
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(
        check.detail.contains("server_url"),
        "o erro nomeado deve apontar a guarda ausente: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_ci_github_without_guard_fails_even_with_forgejo() {
    let dir = temp_fixture("noguardboth");
    write_workflow(&dir, ".forgejo", FORGEJO_FULL);
    write_workflow(&dir, ".github", GITHUB_UNGUARDED);
    let check = evaluate_fixture(&dir);
    assert_eq!(
        check.status,
        CheckStatus::Fail,
        "arquivo do GitHub sem guarda é inválido mesmo com o canônico presente"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_ci_github_with_secret_fails_isolation() {
    let dir = temp_fixture("withsecret");
    let leaked = GITHUB_GUARDED.replace(
        "cargo test",
        "cargo test\n      - run: echo ${{ secrets.MY_TOKEN }}",
    );
    write_workflow(&dir, ".forgejo", FORGEJO_FULL);
    write_workflow(&dir, ".github", &leaked);
    let check = evaluate_fixture(&dir);
    assert_eq!(
        check.status,
        CheckStatus::Fail,
        "arquivo de checks com segredo viola o isolamento"
    );
    assert!(
        check.detail.contains("secrets."),
        "o erro deve nomear o marcador proibido: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_mutation_ci_github_guard_with_double_quotes_passes() {
    let dir = temp_fixture("guardquotes");
    let double_quoted = GITHUB_GUARDED.replace("'https://github.com'", "\"https://github.com\"");
    write_workflow(&dir, ".forgejo", FORGEJO_FULL);
    write_workflow(&dir, ".github", &double_quoted);
    let check = evaluate_fixture(&dir);
    assert_eq!(
        check.status,
        CheckStatus::Pass,
        "a guarda com aspas duplas também é a guarda: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_mutation_ci_github_with_publish_fails_isolation() {
    let dir = temp_fixture("withpublish");
    let leaked = GITHUB_GUARDED.replace("cargo test", "cargo publish --registry gambi");
    write_workflow(&dir, ".forgejo", FORGEJO_FULL);
    write_workflow(&dir, ".github", &leaked);
    let check = evaluate_fixture(&dir);
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(check.detail.contains("cargo publish"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_mutation_ci_github_with_internal_registry_fails_isolation() {
    let dir = temp_fixture("withregistry");
    let leaked = GITHUB_GUARDED.replace(
        "cargo test",
        "cargo test # registry https://gambi.2lp.in/api/packages/lumen/cargo/",
    );
    write_workflow(&dir, ".forgejo", FORGEJO_FULL);
    write_workflow(&dir, ".github", &leaked);
    let check = evaluate_fixture(&dir);
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(check.detail.contains("gambi.2lp.in/api/packages"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_mutation_ci_other_github_workflow_is_out_of_scope() {
    let dir = temp_fixture("otherfile");
    write_workflow(&dir, ".forgejo", FORGEJO_FULL);
    let wf = dir.join(".github").join("workflows");
    std::fs::create_dir_all(&wf).unwrap();
    std::fs::write(wf.join("release.yml"), GITHUB_UNGUARDED).unwrap();
    let check = evaluate_fixture(&dir);
    assert_eq!(
        check.status,
        CheckStatus::Pass,
        "a regra governa o ci.yml canônico, não outros workflows: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_ci_no_workflow_fails_missing() {
    let dir = temp_fixture("none");
    let check = evaluate_fixture(&dir);
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(
        check.detail.contains(".forgejo/workflows/ci.yml"),
        "sem nenhum dos dois caminhos, o erro é o de ausência: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}
