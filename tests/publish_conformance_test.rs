use std::fs;

#[test]
fn test_ci_workflow_publish_and_banca_conformance() {
    let workflow = fs::read_to_string(".forgejo/workflows/ci.yml")
        .expect(".forgejo/workflows/ci.yml deve existir");
    assert!(
        workflow.contains("cargo test"),
        "Workflow deve rodar cargo test"
    );
    assert!(
        workflow.contains("cargo publish --registry gambi"),
        "Workflow deve publicar crate no registry gambi"
    );
    assert!(
        workflow.contains("gambi.2lp.in/api/packages/lumen/cargo/"),
        "Workflow deve apontar para o Cargo Registry canonico do Gambi"
    );
    assert!(
        !workflow.contains("crates.2lp.in") && !workflow.contains("--registry 2lp"),
        "Workflow nao deve usar registry legado crates.2lp.in / 2lp"
    );
    assert!(
        workflow.contains("tar.gz"),
        "Workflow deve empacotar artefatos para a banca"
    );
}
