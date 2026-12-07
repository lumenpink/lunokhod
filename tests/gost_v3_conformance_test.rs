use std::fs;
use std::path::Path;

#[test]
fn test_lunokhod_uses_gost_v3_and_lilya_2_3_0() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));

    assert!(
        !root.join("GOSTVER").exists(),
        "Arquivo legado GOSTVER nao deve existir em GOST v3"
    );
    assert!(
        !root.join(".gost/rules.json").exists(),
        "Arquivo legado .gost/rules.json nao deve existir em GOST v3"
    );
    assert!(
        !root.join(".gost/languages").exists(),
        "Diretorio legado .gost/languages nao deve existir em GOST v3"
    );

    for rel in [
        ".gost/profile.toml",
        ".gost/GOST.md",
        ".gost/rules.toml",
        ".gost/metadata.json",
        ".gost/delivery.toml",
    ] {
        assert!(
            root.join(rel).is_file(),
            "Artefato GOST v3 obrigatorio ausente: {}",
            rel
        );
    }

    let profile = fs::read_to_string(root.join(".gost/profile.toml")).expect("ler profile.toml");
    assert!(
        profile.contains("https://lilya.2lp.in"),
        "profile.toml deve apontar para https://lilya.2lp.in"
    );
    assert!(
        profile.contains("2.3.0"),
        "profile.toml deve fixar versao 2.3.0"
    );
}
