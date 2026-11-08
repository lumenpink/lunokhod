use std::fs;

#[test]
fn test_dockerfile_and_compose_manifest_conformance() {
    let dockerfile =
        fs::read_to_string("Dockerfile").expect("Dockerfile deve existir na raiz do repositorio");
    assert!(
        dockerfile.contains("AS builder"),
        "Dockerfile deve ser multi-stage"
    );
    assert!(
        dockerfile.contains("USER 1000:1000"),
        "Dockerfile deve exigir usuario 1000:1000"
    );

    let compose = fs::read_to_string("compose.yaml")
        .expect("compose.yaml deve existir na raiz do repositorio");
    assert!(
        compose.contains("user: \"1000:1000\""),
        "compose.yaml deve declarar usuario 1000:1000"
    );
    assert!(
        compose.contains("lunokhod"),
        "compose.yaml deve declarar servico lunokhod"
    );
}
