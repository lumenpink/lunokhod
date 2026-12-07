use std::fs;
use std::path::Path;

#[test]
fn test_workflow_uses_ubuntu_latest_and_has_no_broken_ci_yml() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let broken_yml = manifest_dir.join(".forgejo/workflows/ci.yml");
    let active_yaml = manifest_dir.join(".forgejo/workflows/ci.yaml");

    assert!(
        !broken_yml.exists(),
        ".forgejo/workflows/ci.yml duplicado/quebrado nao deve existir"
    );
    assert!(
        active_yaml.is_file(),
        ".forgejo/workflows/ci.yaml deve existir"
    );

    let content = fs::read_to_string(&active_yaml).expect("ler ci.yaml");
    assert!(
        !content.contains("runs-on: native"),
        "ci.yaml nao deve usar runner inexistente 'native'"
    );
    assert!(
        content.contains("runs-on: ubuntu-latest"),
        "ci.yaml deve usar 'runs-on: ubuntu-latest'"
    );
}
