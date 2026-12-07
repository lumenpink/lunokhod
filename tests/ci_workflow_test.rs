use std::fs;
use std::path::Path;

#[test]
fn test_workflow_uses_ubuntu_latest_and_canonical_ci_yml() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let legacy_yaml = manifest_dir.join(".forgejo/workflows/ci.yaml");
    let canonical_yml = manifest_dir.join(".forgejo/workflows/ci.yml");

    assert!(
        !legacy_yaml.exists(),
        ".forgejo/workflows/ci.yaml duplicado nao deve existir"
    );
    assert!(
        canonical_yml.is_file(),
        ".forgejo/workflows/ci.yml canonico deve existir"
    );

    let content = fs::read_to_string(&canonical_yml).expect("ler ci.yml");
    assert!(
        !content.contains("runs-on: native"),
        "ci.yml nao deve usar runner inexistente 'native'"
    );
    assert!(
        content.contains("runs-on: ubuntu-latest"),
        "ci.yml deve usar 'runs-on: ubuntu-latest'"
    );
}
