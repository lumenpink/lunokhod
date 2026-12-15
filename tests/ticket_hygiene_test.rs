//! Testes dos validadores de higiene de tickets (lunokhod#25):
//! GOSPLAN-013 (aceite ausente), GOSPLAN-014 (agregador sem lista viva) e
//! GOSPLAN-015 (dependência não declarada), sobre o registro sincronizado
//! pelo Gossnab em `.antigravity/tickets.md`.
//!
//! Os catálogos-fixture são montados a partir das definições reais das
//! regras no catálogo do repositório — nenhuma cópia de script mora aqui.

use lunokhod::{evaluate_lua_rules_for_scope, load_rules_from_repo};
use lunokhod::{AuditCheck, CheckStatus};
use std::path::{Path, PathBuf};

fn temp_fixture(tag: &str) -> PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("lunokhod_hygiene_{}_{}", tag, nonce));
    std::fs::create_dir_all(dir.join(".gost")).unwrap();
    dir
}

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

fn write_tickets(dir: &Path, entries: &str) {
    std::fs::create_dir_all(dir.join(".antigravity")).unwrap();
    let content = format!(
        "# Active Tickets (SSOT - Gossnab)\n\n> Sincronizado automaticamente pelo Gossnab.\n\n---\n\n{}",
        entries
    );
    std::fs::write(dir.join(".antigravity").join("tickets.md"), content).unwrap();
}

fn entry(number: u32, title: &str, body: &str) -> String {
    format!(
        "## [#{}] {}\n- **Status**: `open`\n- **Labels**: none\n- **Link**: https://gambi.2lp.in/lumen/exemplo/issues/{}\n\n### Description\n{}\n\n---\n",
        number, title, number, body
    )
}

fn evaluate_one(dir: &Path, code: &str) -> AuditCheck {
    let checks = evaluate_lua_rules_for_scope(dir, &[], "en", Some("project"));
    checks
        .into_iter()
        .find(|c| c.code == code)
        .unwrap_or_else(|| panic!("a avaliação deve produzir o veredito de {}", code))
}

const ALL: [&str; 3] = ["GOSPLAN-013", "GOSPLAN-014", "GOSPLAN-015"];

#[test]
fn test_hygiene_passes_without_synced_tickets_file() {
    let dir = temp_fixture("nofile");
    install_rules(&dir, &ALL);
    for code in ALL {
        let check = evaluate_one(&dir, code);
        assert_eq!(
            check.status,
            CheckStatus::Pass,
            "{} deve passar sem registro sincronizado",
            code
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------- GOSPLAN-013: critério de aceite ----------

#[test]
fn test_gosplan013_passes_with_acceptance_section() {
    let dir = temp_fixture("aceiteok");
    install_rules(&dir, &["GOSPLAN-013"]);
    write_tickets(
        &dir,
        &entry(
            7,
            "feat: coisa qualquer",
            "Corpo do ticket.\n\n## Critério de aceite\n- Comportamento X observável.",
        ),
    );
    let check = evaluate_one(&dir, "GOSPLAN-013");
    assert_eq!(check.status, CheckStatus::Pass);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_gosplan013_warns_without_acceptance_section() {
    let dir = temp_fixture("aceitefalta");
    install_rules(&dir, &["GOSPLAN-013"]);
    write_tickets(
        &dir,
        &entry(9, "feat: coisa sem aceite", "Corpo do ticket, sem aceite."),
    );
    let check = evaluate_one(&dir, "GOSPLAN-013");
    assert_eq!(check.status, CheckStatus::Warn);
    assert!(
        check.detail.contains("#9"),
        "o aviso deve nomear o ticket: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_gosplan013_acceptance_in_comment_counts() {
    let dir = temp_fixture("aceitecomentario");
    install_rules(&dir, &["GOSPLAN-013"]);
    let mut e = entry(11, "feat: aceite no comentario", "Corpo sem a seção.");
    e.push_str("\n### Comments (1)\n- **@lumen** (2026-12-15):\n  ## Critério de aceite (gerado na auditoria)\n  - Comportamento X observável.\n");
    write_tickets(&dir, &e);
    let check = evaluate_one(&dir, "GOSPLAN-013");
    assert_eq!(
        check.status,
        CheckStatus::Pass,
        "aceite em comentário vale como aceite do ticket: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------- GOSPLAN-014: agregador e lista viva ----------

#[test]
fn test_gosplan014_passes_aggregator_with_living_list() {
    let dir = temp_fixture("agregadorok");
    install_rules(&dir, &["GOSPLAN-014"]);
    write_tickets(
        &dir,
        &entry(
            50,
            "docs: pacote de revisão (ticket agregador)",
            "Ticket agregador do pacote.\n\n## Lista viva dos membros\n- #2 — aberto\n- #3 — fechado\n- #4 — aberto\n- #5 — aberto",
        ),
    );
    let check = evaluate_one(&dir, "GOSPLAN-014");
    assert_eq!(
        check.status,
        CheckStatus::Pass,
        "agregador com lista viva deve passar: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_gosplan014_warns_aggregator_without_living_list() {
    let dir = temp_fixture("agregadorsemlista");
    install_rules(&dir, &["GOSPLAN-014"]);
    write_tickets(
        &dir,
        &entry(
            50,
            "docs: pacote de revisão (ticket agregador)",
            "Ticket agregador do pacote. Membros serão listados depois, prometo.",
        ),
    );
    let check = evaluate_one(&dir, "GOSPLAN-014");
    assert_eq!(check.status, CheckStatus::Warn);
    assert!(check.detail.contains("#50"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_gosplan014_passes_non_aggregator() {
    let dir = temp_fixture("naoagregador");
    install_rules(&dir, &["GOSPLAN-014"]);
    write_tickets(&dir, &entry(7, "feat: ticket atomico", "Corpo comum."));
    let check = evaluate_one(&dir, "GOSPLAN-014");
    assert_eq!(check.status, CheckStatus::Pass);
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------- GOSPLAN-015: dependência declarada ----------

#[test]
fn test_gosplan015_passes_declared_dependency() {
    let dir = temp_fixture("depok");
    install_rules(&dir, &["GOSPLAN-015"]);
    write_tickets(
        &dir,
        &entry(
            9,
            "feat: depende da base",
            "Este ticket depende de #7 para começar.\n\nDepende de: #7",
        ),
    );
    let check = evaluate_one(&dir, "GOSPLAN-015");
    assert_eq!(
        check.status,
        CheckStatus::Pass,
        "dependência citada e declarada deve passar: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_gosplan015_warns_undeclared_dependency() {
    let dir = temp_fixture("depsemdecl");
    install_rules(&dir, &["GOSPLAN-015"]);
    write_tickets(
        &dir,
        &entry(
            9,
            "feat: depende da base",
            "Este ticket está bloqueado por #7 até a base ficar pronta.",
        ),
    );
    let check = evaluate_one(&dir, "GOSPLAN-015");
    assert_eq!(check.status, CheckStatus::Warn);
    assert!(
        check.detail.contains("#9") && check.detail.contains("#7"),
        "o aviso deve nomear o ticket e a dependência: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_mutation_gosplan013_second_entry_without_acceptance_warns() {
    let dir = temp_fixture("segundo");
    install_rules(&dir, &["GOSPLAN-013"]);
    let entries = format!(
        "{}{}",
        entry(
            7,
            "feat: com aceite",
            "Corpo.\n\n## Critério de aceite\n- X."
        ),
        entry(8, "feat: sem aceite", "Corpo pelado.")
    );
    write_tickets(&dir, &entries);
    let check = evaluate_one(&dir, "GOSPLAN-013");
    assert_eq!(check.status, CheckStatus::Warn);
    assert!(
        check.detail.contains("#8"),
        "deve nomear a segunda entrada: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_mutation_gosplan014_list_marker_with_only_two_members_warns() {
    let dir = temp_fixture("doismembros");
    install_rules(&dir, &["GOSPLAN-014"]);
    write_tickets(
        &dir,
        &entry(
            50,
            "docs: pacote (ticket agregador)",
            "Ticket agregador.\n\n## Lista viva dos membros\n- #2 — aberto\n- #3 — aberto",
        ),
    );
    let check = evaluate_one(&dir, "GOSPLAN-014");
    assert_eq!(
        check.status,
        CheckStatus::Warn,
        "lista viva exige 3+ membros (gatilho do §5.4)"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_mutation_gosplan014_refs_without_list_marker_warns() {
    let dir = temp_fixture("semmarcador");
    install_rules(&dir, &["GOSPLAN-014"]);
    write_tickets(
        &dir,
        &entry(
            50,
            "docs: pacote (ticket agregador)",
            "Ticket agregador relacionado a #2, #3, #4 e #5, sem lista organizada.",
        ),
    );
    let check = evaluate_one(&dir, "GOSPLAN-014");
    assert_eq!(
        check.status,
        CheckStatus::Warn,
        "referências soltas sem marcador de lista não são lista viva"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_mutation_gosplan015_other_dependency_undeclared_warns() {
    let dir = temp_fixture("outradep");
    install_rules(&dir, &["GOSPLAN-015"]);
    write_tickets(
        &dir,
        &entry(
            9,
            "feat: duas dependencias",
            "Depende de: #7\n\nTambém aguarda #8 para fechar o desenho.",
        ),
    );
    let check = evaluate_one(&dir, "GOSPLAN-015");
    assert_eq!(check.status, CheckStatus::Warn);
    assert!(
        check.detail.contains("#8"),
        "deve nomear a dependência não declarada: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_mutation_gosplan015_declaration_in_comment_counts() {
    let dir = temp_fixture("depcomentario");
    install_rules(&dir, &["GOSPLAN-015"]);
    let mut e = entry(
        9,
        "feat: depende da base",
        "Este ticket depende de #7 para começar.",
    );
    e.push_str("\n### Comments (1)\n- **@lumen** (2026-12-15):\n  Depende de: #7\n");
    write_tickets(&dir, &e);
    let check = evaluate_one(&dir, "GOSPLAN-015");
    assert_eq!(
        check.status,
        CheckStatus::Pass,
        "declaração formal em comentário também declara: {}",
        check.detail
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_gosplan015_passes_without_dependency_mentions() {
    let dir = temp_fixture("semdep");
    install_rules(&dir, &["GOSPLAN-015"]);
    write_tickets(
        &dir,
        &entry(
            9,
            "feat: independente",
            "Corpo sem nenhuma menção a outros.",
        ),
    );
    let check = evaluate_one(&dir, "GOSPLAN-015");
    assert_eq!(check.status, CheckStatus::Pass);
    let _ = std::fs::remove_dir_all(&dir);
}
