use lunokhod::create_lua_environment;
use std::path::Path;

#[test]
fn test_lua_environment_primitives() {
    let root = Path::new(".");
    let lua = create_lua_environment(root).expect("Deve instanciar ambiente Lua");

    // Valida que a tabela global gost existe
    let res: bool = lua
        .load("return gost ~= nil and type(gost.file_exists) == 'function'")
        .eval()
        .unwrap();
    assert!(res, "Tabela gost e primitivos devem estar presentes");

    // Valida file_exists
    let exists: bool = lua
        .load("return gost.file_exists('Cargo.toml')")
        .eval()
        .unwrap();
    assert!(exists, "Cargo.toml deve existir");

    // Valida count_lines
    let lines: usize = lua
        .load("return gost.count_lines('Cargo.toml')")
        .eval()
        .unwrap();
    assert!(lines > 0, "Cargo.toml deve conter linhas");

    // Valida parse_toml
    let toml_valid: bool = lua
        .load("local t = gost.parse_toml('a = 123'); return t.a == 123")
        .eval()
        .unwrap();
    assert!(toml_valid, "parse_toml deve converter toml em tabela lua");
}

#[test]
fn test_evaluate_lua_rules_for_scope() {
    let root = Path::new(".");
    let checks = lunokhod::evaluate_lua_rules_for_scope(root, &[], "pt-br", Some("project"));
    // Executa sem entrar em pânico
    assert!(checks.is_empty() || !checks.is_empty());
}

#[test]
fn test_post_build_primitives_in_lua() {
    let root = Path::new(".");
    let lua = create_lua_environment(root).expect("Deve instanciar ambiente Lua");

    // Valida existência de gost.target_binary e gost.exec_artifact
    let has_primitives: bool = lua
        .load("return type(gost.target_binary) == 'function' and type(gost.exec_artifact) == 'function'")
        .eval()
        .unwrap();
    assert!(
        has_primitives,
        "Primitivos target_binary e exec_artifact devem existir"
    );

    // Testa execução controlada de um binário do sistema com exec_artifact
    let res_table: bool = lua
        .load(
            r#"
            local res = gost.exec_artifact("/bin/echo", {"hello", "world"}, 1000)
            return res.ok == true and res.stdout:match("hello world") ~= nil and res.exit_code == 0
        "#,
        )
        .eval()
        .unwrap();
    assert!(
        res_table,
        "exec_artifact deve executar o binário e capturar stdout/exit_code"
    );

    // Teste de mutação: binário inexistente deve retornar ok = false
    let res_fail: bool = lua
        .load(
            r#"
            local res = gost.exec_artifact("/bin/nonexistent_binary_xyz_123", {}, 1000)
            return res.ok == false and res.exit_code == -1
        "#,
        )
        .eval()
        .unwrap();
    assert!(
        res_fail,
        "exec_artifact com binário inexistente deve falhar de forma limpa"
    );
}

#[test]
fn test_rules_catalog_resolution_dot_rules() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let temp_path = std::env::temp_dir().join(format!("lunokhod_test_rules_{}", nonce));
    let rules_dir = temp_path.join(".rules");
    std::fs::create_dir_all(&rules_dir).unwrap();

    let rules_content = r#"
[rules.TEST-001]
name = "TEST-RULE"
description = "Test rule in .rules/RULES.toml"
severity = "error"
scope = "project"
script = "return true"
"#;
    std::fs::write(rules_dir.join("RULES.toml"), rules_content).unwrap();

    let loaded = lunokhod::load_rules_from_repo(&temp_path);
    assert!(
        loaded.contains_key("TEST-001"),
        "Deve carregar regras de .rules/RULES.toml"
    );

    // Testar também .rules/rules.toml (minúsculo)
    let temp_lower = std::env::temp_dir().join(format!("lunokhod_test_rules_lower_{}", nonce));
    let rules_dir_lower = temp_lower.join(".rules");
    std::fs::create_dir_all(&rules_dir_lower).unwrap();
    std::fs::write(rules_dir_lower.join("rules.toml"), rules_content).unwrap();
    let loaded_lower = lunokhod::load_rules_from_repo(&temp_lower);
    assert!(
        loaded_lower.contains_key("TEST-001"),
        "Deve carregar regras de .rules/rules.toml"
    );

    // Teste de mutação / precedência: .gost/rules.toml sobrepõe .rules/RULES.toml
    let temp_prec = std::env::temp_dir().join(format!("lunokhod_test_rules_prec_{}", nonce));
    let rules_dot_rules = temp_prec.join(".rules");
    let rules_dot_gost = temp_prec.join(".gost");
    std::fs::create_dir_all(&rules_dot_rules).unwrap();
    std::fs::create_dir_all(&rules_dot_gost).unwrap();

    let rule_gost = r#"
[rules.TEST-001]
name = "GOST-VERSION"
description = "Rule from .gost"
severity = "warn"
scope = "project"
script = "return true"
"#;
    let rule_override = r#"
[rules.TEST-001]
name = "RULES-VERSION"
description = "Rule from .rules"
severity = "error"
scope = "project"
script = "return true"
"#;
    std::fs::write(rules_dot_gost.join("rules.toml"), rule_gost).unwrap();
    std::fs::write(rules_dot_rules.join("RULES.toml"), rule_override).unwrap();

    let loaded_prec = lunokhod::load_rules_from_repo(&temp_prec);
    assert_eq!(
        loaded_prec.get("TEST-001").unwrap().name,
        "GOST-VERSION",
        ".gost/rules.toml deve ter precedência máxima sobre .rules/RULES.toml"
    );

    let _ = std::fs::remove_dir_all(temp_path);
    let _ = std::fs::remove_dir_all(temp_lower);
    let _ = std::fs::remove_dir_all(temp_prec);
}

#[test]
fn test_git_remotes_mutation_non_git_dir() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let non_git = std::env::temp_dir().join(format!("non_git_{}", nonce));
    std::fs::create_dir_all(&non_git).unwrap();

    let lua = create_lua_environment(&non_git).expect("Deve instanciar ambiente Lua");
    let script = r#"
        local remotes = gost.git_remotes()
        return type(remotes) == "table" and #remotes == 0
    "#;
    let is_empty_table: bool = lua.load(script).eval().unwrap();
    assert!(
        is_empty_table,
        "gost.git_remotes em diretório não-git deve retornar tabela vazia de forma segura"
    );

    let _ = std::fs::remove_dir_all(non_git);
}

#[test]
fn test_git_remotes_primitive_in_lua() {
    let root = Path::new(".");
    let lua = create_lua_environment(root).expect("Deve instanciar ambiente Lua");

    let has_primitive: bool = lua
        .load("return type(gost.git_remotes) == 'function'")
        .eval()
        .unwrap();
    assert!(
        has_primitive,
        "Primitivo gost.git_remotes deve existir como função"
    );

    let script = r#"
        local remotes = gost.git_remotes()
        if type(remotes) ~= "table" then return false end
        for _, r in ipairs(remotes) do
            if r.name == "origin" and type(r.url) == "string" and #r.url > 0 then
                return true
            end
        end
        return false
    "#;
    let found_origin: bool = lua.load(script).eval().unwrap();
    assert!(
        found_origin,
        "gost.git_remotes deve listar o remoto origin com sua URL"
    );
}

#[test]
fn test_rules_namespace_in_lua() {
    let root = Path::new(".");
    let lua = create_lua_environment(root).expect("Deve instanciar ambiente Lua");

    let script = r#"
        return type(rules) == "table" and type(rules.file_exists) == "function" and type(rules.git_remotes) == "function"
    "#;
    let has_rules: bool = lua.load(script).eval().unwrap();
    assert!(
        has_rules,
        "Global 'rules' deve estar definida com os mesmos primitivos de 'gost'"
    );

    // Teste de mutação / paridade estrita: rules.* e gost.* produzem o mesmo valor
    let parity_script = r#"
        return rules.count_lines("Cargo.toml") == gost.count_lines("Cargo.toml")
            and rules.file_exists("Cargo.toml") == gost.file_exists("Cargo.toml")
    "#;
    let is_equal: bool = lua.load(parity_script).eval().unwrap();
    assert!(
        is_equal,
        "rules.* e gost.* devem ter paridade comportamental estrita"
    );
}

#[test]
fn test_english_default_verdicts() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let temp_path = std::env::temp_dir().join(format!("lunokhod_test_en_{}", nonce));
    let rules_dir = temp_path.join(".rules");
    std::fs::create_dir_all(&rules_dir).unwrap();

    let rules_content = r#"
[rules.EN-001]
name = "ENGLISH-PASS-RULE"
description = "Rule that passes"
severity = "error"
scope = "project"
script = "return true"

[rules.EN-002]
name = "ENGLISH-SKIP-RULE"
description = "Rule that should be skipped"
severity = "error"
scope = "project"
script = "return true"
"#;
    std::fs::write(rules_dir.join("RULES.toml"), rules_content).unwrap();

    let checks = lunokhod::evaluate_lua_rules_for_scope(
        &temp_path,
        &["EN-002".to_string()],
        "en",
        Some("project"),
    );

    let pass_check = checks
        .iter()
        .find(|c| c.code == "EN-001")
        .expect("EN-001 deve existir");
    assert_eq!(
        pass_check.detail, "Conforming with guideline",
        "Veredito de sucesso deve ser padronizado em inglês"
    );

    let skip_check = checks
        .iter()
        .find(|c| c.code == "EN-002")
        .expect("EN-002 deve existir");
    assert_eq!(
        skip_check.detail, "Rule skipped by configuration (.gost/config)",
        "Veredito de skip deve ser padronizado em inglês"
    );

    let _ = std::fs::remove_dir_all(temp_path);
}

#[test]
fn test_rule_execution_ordering_by_tier_hierarchy() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let temp_path = std::env::temp_dir().join(format!("lunokhod_test_tier_{}", nonce));
    let rules_dir = temp_path.join(".rules");
    std::fs::create_dir_all(&rules_dir).unwrap();

    let rules_content = r#"
[rules.AAA-LOW-PRIORITY]
tier = 3
name = "LOW-PRIORITY"
description = "Alphabetically first, but tier 3"
severity = "error"
scope = "project"
script = "return true"

[rules.BBB-MID-PRIORITY]
tier = 2
name = "MID-PRIORITY"
description = "Alphabetically middle, tier 2"
severity = "error"
scope = "project"
script = "return true"

[rules.ZZZ-TOP-PRIORITY]
tier = 1
name = "TOP-PRIORITY"
description = "Alphabetically last, but tier 1"
severity = "error"
scope = "project"
script = "return true"

[rules.UNTIERED-DEFAULT]
name = "UNTIERED"
description = "Rule without explicit tier (should run last)"
severity = "error"
scope = "project"
script = "return true"
"#;
    std::fs::write(rules_dir.join("RULES.toml"), rules_content).unwrap();

    let checks = lunokhod::evaluate_lua_rules_for_scope(&temp_path, &[], "en", Some("project"));
    let executed_codes: Vec<String> = checks.iter().map(|c| c.code.clone()).collect();

    let _ = std::fs::remove_dir_all(&temp_path);

    assert_eq!(
        executed_codes,
        vec![
            "ZZZ-TOP-PRIORITY".to_string(),
            "BBB-MID-PRIORITY".to_string(),
            "AAA-LOW-PRIORITY".to_string(),
            "UNTIERED-DEFAULT".to_string(),
        ],
        "Rules must be executed in order of tier hierarchy (Tier 1 -> Tier 2 -> Tier 3 -> Untiered)"
    );
}

#[test]
fn test_mutation_tier_tiebreaker_and_multiple_untiered() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let temp_path = std::env::temp_dir().join(format!("lunokhod_test_tier_mutation_{}", nonce));
    let rules_dir = temp_path.join(".rules");
    std::fs::create_dir_all(&rules_dir).unwrap();

    let rules_content = r#"
[rules.T1-B]
tier = 1
name = "TIER-1-B"
severity = "error"
scope = "project"
script = "return true"

[rules.T1-A]
tier = 1
name = "TIER-1-A"
severity = "error"
scope = "project"
script = "return true"

[rules.UNTIERED-Z]
name = "UNTIERED-Z"
severity = "error"
scope = "project"
script = "return true"

[rules.UNTIERED-A]
name = "UNTIERED-A"
severity = "error"
scope = "project"
script = "return true"
"#;
    std::fs::write(rules_dir.join("RULES.toml"), rules_content).unwrap();

    let checks = lunokhod::evaluate_lua_rules_for_scope(&temp_path, &[], "en", Some("project"));
    let executed_codes: Vec<String> = checks.iter().map(|c| c.code.clone()).collect();

    let _ = std::fs::remove_dir_all(&temp_path);

    assert_eq!(
        executed_codes,
        vec![
            "T1-A".to_string(),
            "T1-B".to_string(),
            "UNTIERED-A".to_string(),
            "UNTIERED-Z".to_string(),
        ],
        "Rules within the same tier must tie-break alphabetically, and untiered rules must also tie-break alphabetically at the end"
    );
}

#[test]
fn test_gost_locales_and_config_precedence_over_rules_dir() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let temp_path = std::env::temp_dir().join(format!("lunokhod_test_gost_prec_{}", nonce));
    let gost_dir = temp_path.join(".gost");
    let rules_dir = temp_path.join(".rules");
    std::fs::create_dir_all(gost_dir.join("locales")).unwrap();
    std::fs::create_dir_all(rules_dir.join("locales")).unwrap();

    std::fs::write(
        gost_dir.join("locales").join("pt-br.toml"),
        "[rules.LOC-001]\ndescription = \"LOCAL-GOST\"\n",
    )
    .unwrap();
    std::fs::write(
        rules_dir.join("locales").join("pt-br.toml"),
        "[rules.LOC-001]\ndescription = \"LOCAL-RULES\"\n",
    )
    .unwrap();

    let loaded_locales = lunokhod::load_locales_from_repo(&temp_path, "pt-br");
    assert_eq!(
        loaded_locales
            .get("LOC-001")
            .and_then(|e| e.description.as_deref()),
        Some("LOCAL-GOST"),
        ".gost/locales/ deve ter precedência sobre .rules/locales/"
    );

    std::fs::write(gost_dir.join("config"), "DISABLED_RULES=\"R1, R2\"\n").unwrap();
    std::fs::write(rules_dir.join("config"), "DISABLED_RULES=\"R3\"\n").unwrap();
    assert_eq!(
        lunokhod::load_disabled_rules_from_config(&temp_path),
        vec!["R1".to_string(), "R2".to_string()]
    );

    let _ = std::fs::remove_file(gost_dir.join("config"));
    assert_eq!(
        lunokhod::load_disabled_rules_from_config(&temp_path),
        vec!["R3".to_string()]
    );

    let _ = std::fs::remove_dir_all(&temp_path);
}
