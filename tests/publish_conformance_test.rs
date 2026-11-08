use std::fs;

#[test]
fn test_ci_workflow_publish_and_banca_conformance() {
    let workflow = fs::read_to_string(".forgejo/workflows/ci.yaml")
        .expect(".forgejo/workflows/ci.yaml deve existir");
    assert!(
        workflow.contains("cargo test"),
        "Workflow deve rodar cargo test"
    );
    assert!(
        workflow.contains("cargo publish"),
        "Workflow deve publicar crate no registry"
    );
    assert!(
        workflow.contains("crates.2lp.in") || workflow.contains("2lp"),
        "Workflow deve apontar para registry 2lp"
    );
    assert!(
        workflow.contains("tar.gz"),
        "Workflow deve empacotar artefatos para a banca"
    );
}
