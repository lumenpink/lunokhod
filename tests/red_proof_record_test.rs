//! Testes da regra GOSPLAN-016 (RED-PROOF-RECORD-HISTORY), lunokhod#20.
//!
//! A regra confere, no histórico git (escopo `git-history`), o registro da
//! prova de vermelho gerado pelo cccp no commit de fase 4 (cccp#207): o
//! trailer `Red-Proof: pre=<sha> tests=<n> failed=<nomes>` precisa existir,
//! estar bem-formado, apontar para o pai real do commit de fase 4 e ter uma
//! fase 5 posterior do mesmo ticket. Sem registro válido, o ciclo é dado
//! como não comprovado.
//!
//! Os fixtures são repositórios git temporários criados com `git`, e o
//! catálogo-fixture é montado a partir da definição real da GOSPLAN-016 no
//! catálogo do repositório — nenhuma cópia de script mora aqui. O suporte do
//! motor (`parents` em `gost.git_commits`) é testado no mesmo arquivo.

use lunokhod::{create_lua_environment, evaluate_lua_rules_for_scope, load_rules_from_repo};
use lunokhod::{AuditCheck, CheckStatus};
use std::path::{Path, PathBuf};
use std::process::Command;

fn temp_fixture(tag: &str) -> PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("lunokhod_redproof_{}_{}", tag, nonce));
    std::fs::create_dir_all(dir.join(".gost")).unwrap();
    dir
}

/// Instala no fixture a definição real da GOSPLAN-016, lida do catálogo do
/// repositório.
fn install_rule(dir: &Path) {
    let rules = load_rules_from_repo(Path::new(env!("CARGO_MANIFEST_DIR")));
    let rule = rules
        .get("GOSPLAN-016")
        .expect("catálogo do repositório deve conter a regra GOSPLAN-016");
    let mut content = String::new();
    content.push_str("[rules.GOSPLAN-016]\n");
    if let Some(tier) = rule.tier {
        content.push_str(&format!("tier = {}\n", tier));
    }
    content.push_str(&format!("name = {:?}\n", rule.name));
    content.push_str(&format!("description = {:?}\n", rule.description));
    content.push_str(&format!("severity = {:?}\n", rule.severity));
    content.push_str(&format!("scope = {:?}\n", rule.scope));
    content.push_str(&format!("script = '''\n{}'''\n", rule.script));
    content.push_str("\n[rules.GOSPLAN-016.messages]\n");
    for (k, v) in &rule.messages {
        content.push_str(&format!("{} = {:?}\n", k, v));
    }
    std::fs::write(dir.join(".gost").join("rules.toml"), content).unwrap();
}

fn evaluate_fixture(dir: &Path) -> AuditCheck {
    let checks = evaluate_lua_rules_for_scope(dir, &[], "en", Some("git-history"));
    checks
        .into_iter()
        .find(|c| c.code == "GOSPLAN-016")
        .expect("a avaliação deve produzir o veredito da GOSPLAN-016")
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

fn trailer(pre: &str) -> String {
    format!("Red-Proof: pre={} tests=3 failed=test_a,test_b", pre)
}

/// Monta a base comum: fixture + regra instalada + repo git com um commit
/// inicial. Retorna o SHA do commit base (o pai real do commit de fase 4).
fn fixture_with_base(tag: &str) -> (PathBuf, String) {
    let dir = temp_fixture(tag);
    install_rule(&dir);
    git_init(&dir);
    let base = git_commit(&dir, "chore: base do fixture", "commit inicial");
    (dir, base)
}

// ---------- Lado que passa ----------

#[test]
fn test_valid_record_with_full_pre_passes() {
    let (dir, base) = fixture_with_base("validfull");
    git_commit(
        &dir,
        "test: testes novos (ref #42 - ph4)",
        &trailer(&base),
    );
    git_commit(&dir, "feat: implementacao (ref #42 - ph5)", "verde");
    let check = evaluate_fixture(&dir);
    assert_eq!(
        check.status,
        CheckStatus::Pass,
        "registro válido deve passar: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_valid_record_with_short_pre_passes() {
    let (dir, base) = fixture_with_base("validshort");
    let short = &base[..7];
    git_commit(&dir, "test: testes novos (ref #42 - ph4)", &trailer(short));
    git_commit(&dir, "feat: implementacao (ref #42 - ph5)", "verde");
    let check = evaluate_fixture(&dir);
    assert_eq!(
        check.status,
        CheckStatus::Pass,
        "pre curto (prefixo do pai) deve passar: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_history_without_phases_4_and_5_passes() {
    let (dir, _base) = fixture_with_base("fasttrack");
    git_commit(&dir, "docs: especificar (ref #42 - ph3)", "spec");
    git_commit(&dir, "docs: fechar (closes #42 - ph9)", "laudo");
    let check = evaluate_fixture(&dir);
    assert_eq!(
        check.status,
        CheckStatus::Pass,
        "fast-track sem fases 4/5 não é julgado: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------- Lado que dispara ----------

#[test]
fn test_ph4_without_trailer_fails_missing() {
    let (dir, _base) = fixture_with_base("notrailer");
    let ph4 = git_commit(&dir, "test: testes novos (ref #42 - ph4)", "sem registro");
    git_commit(&dir, "feat: implementacao (ref #42 - ph5)", "verde");
    let check = evaluate_fixture(&dir);
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(
        check.detail.contains(&ph4),
        "o erro deve nomear o commit de fase 4: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_ph4_with_zero_tests_fails_invalid() {
    let (dir, base) = fixture_with_base("zerotests");
    let body = format!("Red-Proof: pre={} tests=0 failed=test_a", base);
    git_commit(&dir, "test: testes novos (ref #42 - ph4)", &body);
    git_commit(&dir, "feat: implementacao (ref #42 - ph5)", "verde");
    let check = evaluate_fixture(&dir);
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(
        check.detail.contains("malformed") || check.detail.contains("invalid"),
        "o erro deve indicar registro inválido: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_ph4_without_failed_list_fails_invalid() {
    let (dir, base) = fixture_with_base("nofailed");
    let body = format!("Red-Proof: pre={} tests=3", base);
    git_commit(&dir, "test: testes novos (ref #42 - ph4)", &body);
    git_commit(&dir, "feat: implementacao (ref #42 - ph5)", "verde");
    let check = evaluate_fixture(&dir);
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(
        check.detail.contains("malformed") || check.detail.contains("invalid"),
        "prova sem vermelho não é prova: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_ph4_with_divergent_pre_fails() {
    let (dir, _base) = fixture_with_base("divergent");
    let ph4 = git_commit(
        &dir,
        "test: testes novos (ref #42 - ph4)",
        &trailer("abcdefabcdefabcdefabcdefabcdefabcdefabcd"),
    );
    git_commit(&dir, "feat: implementacao (ref #42 - ph5)", "verde");
    let check = evaluate_fixture(&dir);
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(
        check.detail.contains(&ph4),
        "o erro deve nomear o commit divergente: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_ph4_without_later_ph5_fails() {
    let (dir, base) = fixture_with_base("noph5");
    git_commit(&dir, "test: testes novos (ref #42 - ph4)", &trailer(&base));
    let check = evaluate_fixture(&dir);
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(
        check.detail.contains("Phase 5") || check.detail.contains("ph5"),
        "o erro deve indicar a fase 5 ausente: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_ph5_without_ph4_fails_missing() {
    let (dir, _base) = fixture_with_base("noph4");
    let ph5 = git_commit(&dir, "feat: implementacao (ref #42 - ph5)", "verde direto");
    let check = evaluate_fixture(&dir);
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(
        check.detail.contains(&ph5),
        "o erro deve nomear o commit de fase 5 órfão: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_ph5_of_another_ticket_does_not_count() {
    let (dir, base) = fixture_with_base("otherticket");
    git_commit(&dir, "test: testes novos (ref #42 - ph4)", &trailer(&base));
    git_commit(&dir, "feat: outra frente (ref #77 - ph5)", "verde alheio");
    let check = evaluate_fixture(&dir);
    assert_eq!(
        check.status,
        CheckStatus::Fail,
        "fase 5 de outro ticket não comprova o ciclo"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------- Mutantes e fronteiras (fase 7) ----------

#[test]
fn test_ph4_with_non_hex_pre_fails_invalid() {
    let (dir, _base) = fixture_with_base("nonhex");
    let body = "Red-Proof: pre=zzzzzzz tests=3 failed=test_a".to_string();
    git_commit(&dir, "test: testes novos (ref #42 - ph4)", &body);
    git_commit(&dir, "feat: implementacao (ref #42 - ph5)", "verde");
    let check = evaluate_fixture(&dir);
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(
        check.detail.contains("malformed") || check.detail.contains("invalid"),
        "pre não-hex deve ser inválido: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_ph5_before_ph4_does_not_count() {
    let (dir, base) = fixture_with_base("ph5before");
    // Um ciclo anterior completo e um novo ph4 sem ph5 posterior: a fase 5
    // antiga, mais velha que o ph4, não comprova o ciclo novo.
    git_commit(&dir, "test: ciclo um (ref #42 - ph4)", &trailer(&base));
    let ph5_old = git_commit(&dir, "feat: ciclo um (ref #42 - ph5)", "verde");
    git_commit(&dir, "test: ciclo dois (ref #42 - ph4)", &trailer(&ph5_old));
    let check = evaluate_fixture(&dir);
    assert_eq!(
        check.status,
        CheckStatus::Fail,
        "fase 5 anterior ao ph4 não conta como posterior"
    );
    assert!(
        check.detail.contains("Phase 5") || check.detail.contains("ph5"),
        "o erro deve indicar a fase 5 ausente: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_complete_cycle_does_not_shield_broken_cycle() {
    let (dir, base) = fixture_with_base("twotickets");
    git_commit(&dir, "test: ciclo bom (ref #42 - ph4)", &trailer(&base));
    git_commit(&dir, "feat: ciclo bom (ref #42 - ph5)", "verde");
    let broken = git_commit(&dir, "test: ciclo quebrado (ref #77 - ph4)", "sem registro");
    git_commit(&dir, "feat: ciclo quebrado (ref #77 - ph5)", "verde");
    let check = evaluate_fixture(&dir);
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(
        check.detail.contains(&broken),
        "o erro deve nomear o ph4 do ciclo quebrado: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------- Suporte do motor: parents em gost.git_commits ----------

#[test]
fn test_git_commits_exposes_parents() {
    let dir = temp_fixture("parents");
    git_init(&dir);
    let base = git_commit(&dir, "chore: base", "raiz");
    let child = git_commit(&dir, "feat: filho", "segundo");
    let lua = create_lua_environment(&dir).expect("ambiente Lua");
    let (n_parents_child, parent_of_child, n_parents_root): (usize, String, usize) = lua
        .load(
            "local cs = gost.git_commits(10)\n\
             return #cs[1].parents, cs[1].parents[1], #cs[2].parents",
        )
        .eval()
        .unwrap();
    assert_eq!(n_parents_child, 1);
    assert_eq!(parent_of_child, base);
    assert_eq!(n_parents_root, 0);
    assert!(!child.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_git_commits_exposes_merge_parents() {
    let dir = temp_fixture("mergeparents");
    git_init(&dir);
    git_commit(&dir, "chore: base", "raiz");
    git(&dir, &["checkout", "-q", "-b", "feat/lateral"]);
    git_commit(&dir, "feat: lateral", "ramo");
    git(&dir, &["checkout", "-q", "main"]);
    git_commit(&dir, "feat: principal", "trunk");
    git(
        &dir,
        &[
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "user.name=Fixture",
            "-c",
            "commit.gpgsign=false",
            "merge",
            "-q",
            "--no-ff",
            "-m",
            "Merge feat/lateral",
            "feat/lateral",
        ],
    );
    let lua = create_lua_environment(&dir).expect("ambiente Lua");
    let n_parents_merge: usize = lua
        .load("local cs = gost.git_commits(10)\nreturn #cs[1].parents")
        .eval()
        .unwrap();
    assert_eq!(n_parents_merge, 2, "commit de merge deve expor os dois pais");
    let _ = std::fs::remove_dir_all(&dir);
}
