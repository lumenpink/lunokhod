//! Engine Lunokhod para avaliação de regras e conformidade GOST.

use mlua::{Lua, LuaSerdeExt, Value};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CheckStatus {
    Pass,
    Fail,
    Warn,
    Skip,
}

impl std::fmt::Display for CheckStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CheckStatus::Pass => write!(f, "PASS"),
            CheckStatus::Fail => write!(f, "FAIL"),
            CheckStatus::Warn => write!(f, "WARN"),
            CheckStatus::Skip => write!(f, "SKIP"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditCheck {
    pub code: String,
    pub title: String,
    pub detail: String,
    pub status: CheckStatus,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct RulesManifest {
    #[serde(default)]
    pub rules: HashMap<String, RuleDefinition>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct RuleDefinition {
    #[serde(default)]
    pub tier: Option<u32>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub severity: String,
    #[serde(default)]
    pub scope: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub docs_url: Option<String>,
    #[serde(default)]
    pub script: String,
    #[serde(default)]
    pub messages: HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct LocaleManifest {
    #[serde(default)]
    pub rules: HashMap<String, LocaleRuleEntry>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct LocaleRuleEntry {
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub messages: HashMap<String, String>,
}

pub fn list_files_recursive(dir: &Path, base: &Path) -> Vec<String> {
    let mut files = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Ok(rel) = path.strip_prefix(base) {
                    files.push(rel.to_string_lossy().to_string());
                }
            } else if path.is_dir() {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                if name != ".git" && name != "target" && name != "node_modules" {
                    files.extend(list_files_recursive(&path, base));
                }
            }
        }
    }
    files
}

pub fn create_lua_environment(root: &Path) -> mlua::Result<Lua> {
    let lua = Lua::new();
    let root_path = root.to_path_buf();

    let gost = lua.create_table()?;

    // 1. gost.file_exists(path)
    let rp = root_path.clone();
    let file_exists = lua.create_function(move |_, path: String| {
        let p = rp.join(&path);
        Ok(p.exists())
    })?;
    gost.set("file_exists", file_exists)?;

    // 2. gost.is_dir(path)
    let rp = root_path.clone();
    let is_dir = lua.create_function(move |_, path: String| {
        let p = rp.join(&path);
        Ok(p.is_dir())
    })?;
    gost.set("is_dir", is_dir)?;

    // 3. gost.read_file(path)
    let rp = root_path.clone();
    let read_file = lua.create_function(move |_, path: String| {
        let p = rp.join(&path);
        let content = fs::read_to_string(p).ok();
        Ok(content)
    })?;
    gost.set("read_file", read_file)?;

    // 4. gost.count_lines(text_or_path)
    // Semântica dupla (lunokhod#19): se o argumento é um arquivo existente,
    // conta as linhas do arquivo; senão, conta as linhas da própria string.
    // Regras como GOSPLAN-003/KOLLONTAI-001 chamam count_lines sobre
    // conteúdo (corpo de commit, texto de arquivo já lido), não sobre
    // caminhos — a semântica só-de-arquivo retornava 0 para essas chamadas.
    let rp = root_path.clone();
    let count_lines = lua.create_function(move |_, text: String| {
        let p = rp.join(&text);
        if p.is_file() {
            let count = match fs::read_to_string(p) {
                Ok(s) => s.lines().count(),
                Err(_) => 0,
            };
            return Ok(count);
        }
        if text.is_empty() {
            return Ok(0);
        }
        Ok(text.lines().count())
    })?;
    gost.set("count_lines", count_lines)?;

    // 5. gost.list_files(dir)
    let rp = root_path.clone();
    let list_files = lua.create_function(move |lua, dir_str: Option<String>| {
        let target_dir = match dir_str {
            Some(d) if !d.is_empty() => rp.join(d),
            _ => rp.clone(),
        };
        let files = list_files_recursive(&target_dir, &rp);
        let table = lua.create_table()?;
        for (i, f) in files.into_iter().enumerate() {
            table.set(i + 1, f)?;
        }
        Ok(table)
    })?;
    gost.set("list_files", list_files)?;

    // 6. gost.git_branch()
    let rp = root_path.clone();
    let git_branch = lua.create_function(move |_, ()| {
        if let Ok(repo) = git2::Repository::open(&rp) {
            if let Ok(head) = repo.head() {
                if let Some(name) = head.shorthand() {
                    return Ok(Some(name.to_string()));
                }
            }
        }
        Ok(None)
    })?;
    gost.set("git_branch", git_branch)?;

    // 7. gost.git_commits(limit)
    let rp = root_path.clone();
    let git_commits = lua.create_function(move |lua, limit: Option<usize>| {
        let max_commits = limit.unwrap_or(10);
        let list = lua.create_table()?;

        if let Ok(repo) = git2::Repository::open(&rp) {
            if let Ok(mut revwalk) = repo.revwalk() {
                if revwalk.push_head().is_ok() {
                    let mut idx = 1;
                    for oid_res in revwalk {
                        if idx > max_commits {
                            break;
                        }
                        if let Ok(oid) = oid_res {
                            if let Ok(commit) = repo.find_commit(oid) {
                                let commit_table = lua.create_table()?;
                                commit_table.set("hash", commit.id().to_string())?;
                                let msg = commit.message().unwrap_or_default();
                                let mut lines = msg.lines();
                                let header = lines.next().unwrap_or_default().to_string();
                                let body = lines.collect::<Vec<_>>().join("\n");
                                commit_table.set("header", header)?;
                                commit_table.set("body", body)?;
                                commit_table.set(
                                    "author",
                                    commit.author().name().unwrap_or_default().to_string(),
                                )?;
                                // parents: SHAs completos dos pais (vazio em
                                // commit raiz, 2+ em merge). Aditivo: regras
                                // que conferem registros contra a árvore real
                                // (ex.: GOSPLAN-016, lunokhod#20) precisam do
                                // pai real do commit.
                                let parents_table = lua.create_table()?;
                                for (p_idx, parent_id) in commit.parent_ids().enumerate() {
                                    parents_table.set(p_idx + 1, parent_id.to_string())?;
                                }
                                commit_table.set("parents", parents_table)?;
                                list.set(idx, commit_table)?;
                                idx += 1;
                            }
                        }
                    }
                }
            }
        }

        Ok(list)
    })?;
    gost.set("git_commits", git_commits)?;

    // 7.1 gost.git_remotes()
    let rp = root_path.clone();
    let git_remotes = lua.create_function(move |lua, ()| {
        let list = lua.create_table()?;
        if let Ok(repo) = git2::Repository::open(&rp) {
            if let Ok(remotes) = repo.remotes() {
                let mut idx = 1;
                for name in remotes.iter().flatten() {
                    if let Ok(remote) = repo.find_remote(name) {
                        let rem_tbl = lua.create_table()?;
                        rem_tbl.set("name", name)?;
                        rem_tbl.set("url", remote.url().unwrap_or_default())?;
                        rem_tbl.set("push_url", remote.pushurl().unwrap_or_default())?;
                        list.set(idx, rem_tbl)?;
                        idx += 1;
                    }
                }
            }
        }
        Ok(list)
    })?;
    gost.set("git_remotes", git_remotes)?;

    // 8. gost.parse_toml(content)
    let parse_toml = lua.create_function(|lua, content: String| {
        if let Ok(val) = toml::from_str::<toml::Value>(&content) {
            return lua.to_value(&val);
        }
        Ok(Value::Nil)
    })?;
    gost.set("parse_toml", parse_toml)?;

    // 9. gost.parse_json(content)
    let parse_json = lua.create_function(|lua, content: String| {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) {
            return lua.to_value(&val);
        }
        Ok(Value::Nil)
    })?;
    gost.set("parse_json", parse_json)?;

    // 10. gost.target_binary()
    let rp_bin = root_path.clone();
    let target_binary = lua.create_function(move |_, ()| {
        if let Ok(bin) = std::env::var("GOST_TARGET_BINARY") {
            if !bin.is_empty() {
                return Ok(Some(bin));
            }
        }
        if let Ok(bin) = std::env::var("TARGET_BINARY") {
            if !bin.is_empty() {
                return Ok(Some(bin));
            }
        }
        let cargo_toml = rp_bin.join("Cargo.toml");
        if cargo_toml.is_file() {
            if let Ok(content) = fs::read_to_string(&cargo_toml) {
                if let Ok(val) = toml::from_str::<toml::Value>(&content) {
                    if let Some(pkg_name) = val
                        .get("package")
                        .and_then(|p| p.get("name"))
                        .and_then(|n| n.as_str())
                    {
                        let candidate_debug = rp_bin.join("target/debug").join(pkg_name);
                        if candidate_debug.is_file() {
                            return Ok(Some(candidate_debug.to_string_lossy().to_string()));
                        }
                        let candidate_release = rp_bin.join("target/release").join(pkg_name);
                        if candidate_release.is_file() {
                            return Ok(Some(candidate_release.to_string_lossy().to_string()));
                        }
                    }
                }
            }
        }
        Ok(None)
    })?;
    gost.set("target_binary", target_binary)?;

    // 11. gost.exec_artifact(bin_path, args, timeout_ms)
    let rp_exec = root_path;
    let exec_artifact = lua.create_function(
        move |lua,
              (bin_str, args_table, timeout_ms): (
            String,
            Option<mlua::Table>,
            Option<u64>,
        )| {
            let bin_path = if bin_str.starts_with('/') {
                std::path::PathBuf::from(bin_str)
            } else {
                rp_exec.join(&bin_str)
            };

            let mut cmd = std::process::Command::new(&bin_path);
            if let Some(tbl) = args_table {
                for (_, arg) in tbl.pairs::<usize, String>().flatten() {
                    cmd.arg(arg);
                }
            }

            cmd.stdout(std::process::Stdio::piped());
            cmd.stderr(std::process::Stdio::piped());

            let timeout = std::time::Duration::from_millis(timeout_ms.unwrap_or(3000));
            let start = std::time::Instant::now();

            let mut child = match cmd.spawn() {
                Ok(c) => c,
                Err(e) => {
                    let res = lua.create_table()?;
                    res.set("ok", false)?;
                    res.set("exit_code", -1)?;
                    res.set("stdout", "")?;
                    res.set("stderr", e.to_string())?;
                    res.set("signal", mlua::Value::Nil)?;
                    return Ok(res);
                }
            };

            let mut exit_status = None;
            while start.elapsed() < timeout {
                match child.try_wait() {
                    Ok(Some(status)) => {
                        exit_status = Some(status);
                        break;
                    }
                    Ok(None) => {
                        std::thread::sleep(std::time::Duration::from_millis(10));
                    }
                    Err(_) => break,
                }
            }

            if exit_status.is_none() {
                let _ = child.kill();
                let _ = child.wait();
                let res = lua.create_table()?;
                res.set("ok", false)?;
                res.set("exit_code", -1)?;
                res.set("stdout", "")?;
                res.set("stderr", "Execution timed out")?;
                res.set("signal", mlua::Value::Nil)?;
                return Ok(res);
            }

            let status = exit_status.unwrap();
            let mut stdout_str = String::new();
            let mut stderr_str = String::new();
            if let Some(mut out) = child.stdout.take() {
                use std::io::Read;
                let _ = out.read_to_string(&mut stdout_str);
            }
            if let Some(mut err) = child.stderr.take() {
                use std::io::Read;
                let _ = err.read_to_string(&mut stderr_str);
            }

            let res = lua.create_table()?;
            res.set("ok", status.success())?;
            res.set("exit_code", status.code())?;
            #[cfg(unix)]
            {
                use std::os::unix::process::ExitStatusExt;
                res.set("signal", status.signal())?;
            }
            #[cfg(not(unix))]
            {
                res.set("signal", mlua::Value::Nil)?;
            }
            res.set("stdout", stdout_str)?;
            res.set("stderr", stderr_str)?;
            Ok(res)
        },
    )?;
    gost.set("exec_artifact", exec_artifact)?;

    lua.globals().set("rules", gost.clone())?;
    lua.globals().set("gost", gost)?;
    Ok(lua)
}

pub fn load_rules_from_repo(root: &Path) -> HashMap<String, RuleDefinition> {
    let mut all_rules = HashMap::new();
    let candidates = [
        root.join(".gost").join("rules.toml"),
        root.join("rules.toml"),
        root.join("specs").join("rules.toml"),
        root.join(".rules").join("RULES.toml"),
        root.join(".rules").join("rules.toml"),
    ];

    for candidate in &candidates {
        if candidate.is_file() {
            if let Ok(content) = fs::read_to_string(candidate) {
                if let Ok(manifest) = toml::from_str::<RulesManifest>(&content) {
                    for (k, v) in manifest.rules {
                        all_rules.entry(k).or_insert(v);
                    }
                }
            }
        }
    }

    all_rules
}

pub fn load_locales_from_repo(root: &Path, lang: &str) -> HashMap<String, LocaleRuleEntry> {
    let mut all_locales = HashMap::new();
    let file_names = [
        format!("{}.toml", lang),
        "en.toml".to_string(),
        "pt-br.toml".to_string(),
    ];

    for fname in &file_names {
        let candidates = [
            root.join(".gost").join("locales").join(fname),
            root.join("locales").join(fname),
            root.join("specs").join("locales").join(fname),
            root.join(".rules").join("locales").join(fname),
        ];

        for candidate in &candidates {
            if candidate.is_file() {
                if let Ok(content) = fs::read_to_string(candidate) {
                    if let Ok(manifest) = toml::from_str::<LocaleManifest>(&content) {
                        for (k, v) in manifest.rules {
                            all_locales.entry(k).or_insert(v);
                        }
                    }
                }
            }
        }
    }

    all_locales
}

pub fn load_disabled_rules_from_config(root: &Path) -> Vec<String> {
    let candidates = [
        root.join(".gost").join("config"),
        root.join(".rules").join("config"),
    ];
    for config_path in &candidates {
        if let Ok(content) = fs::read_to_string(config_path) {
            let mut disabled = Vec::new();
            for line in content.lines() {
                let trimmed = line.trim();
                if let Some(rest) = trimmed.strip_prefix("DISABLED_RULES=") {
                    let clean = rest.trim_matches('"').trim_matches('\'');
                    for item in clean.split(',') {
                        let rule = item.trim();
                        if !rule.is_empty() {
                            disabled.push(rule.to_string());
                        }
                    }
                }
            }
            return disabled;
        }
    }
    Vec::new()
}

pub fn interpolate_message(template: &str, params: &HashMap<String, String>) -> String {
    let mut result = template.to_string();
    for (key, val) in params {
        result = result.replace(&format!("{{{}}}", key), val);
    }
    result
}

pub fn evaluate_lua_rules(root: &Path, disabled_rules: &[String], lang: &str) -> Vec<AuditCheck> {
    evaluate_lua_rules_for_scope(root, disabled_rules, lang, None)
}

pub fn evaluate_lua_rules_for_scope(
    root: &Path,
    disabled_rules: &[String],
    lang: &str,
    target_scope: Option<&str>,
) -> Vec<AuditCheck> {
    let mut checks = Vec::new();
    let rules = load_rules_from_repo(root);
    if rules.is_empty() {
        return checks;
    }

    let locales = load_locales_from_repo(root, lang);
    let lua = match create_lua_environment(root) {
        Ok(l) => l,
        Err(e) => {
            checks.push(AuditCheck {
                code: "LUA-ENV-ERROR".to_string(),
                title: "Falha na Inicialização do Interpretador Lua".to_string(),
                detail: e.to_string(),
                status: CheckStatus::Fail,
            });
            return checks;
        }
    };

    let mut rule_keys: Vec<_> = rules.keys().cloned().collect();
    rule_keys.sort_by(|a, b| {
        let tier_a = rules.get(a).and_then(|r| r.tier).unwrap_or(u32::MAX);
        let tier_b = rules.get(b).and_then(|r| r.tier).unwrap_or(u32::MAX);
        tier_a.cmp(&tier_b).then_with(|| a.cmp(b))
    });

    for code in rule_keys {
        let rule = &rules[&code];

        // Scope filtering
        if let Some(target) = target_scope {
            let rule_scope = rule.scope.trim().to_ascii_lowercase();
            let target_lower = target.trim().to_ascii_lowercase();
            if target_lower == "project" {
                if rule_scope == "commit-msg"
                    || rule_scope == "pre-push"
                    || rule_scope == "git-history"
                    || rule_scope == "post-build"
                {
                    continue;
                }
            } else if !rule_scope.is_empty() && rule_scope != target_lower {
                continue;
            }
        }

        if disabled_rules.iter().any(|d| d == &code) {
            checks.push(AuditCheck {
                code: code.clone(),
                title: format!("Rule {}", code),
                detail: "Rule skipped by configuration (.gost/config)".to_string(),
                status: CheckStatus::Skip,
            });
            continue;
        }

        let title = rule.name.clone();

        match lua.load(&rule.script).eval::<mlua::MultiValue>() {
            Ok(values) => {
                let first = values.iter().next();
                if let Some(Value::Boolean(true)) = first {
                    checks.push(AuditCheck {
                        code: code.clone(),
                        title,
                        detail: "Conforming with guideline".to_string(),
                        status: CheckStatus::Pass,
                    });
                } else if let Some(Value::Boolean(false)) = first {
                    let status = match rule.severity.to_lowercase().as_str() {
                        "warn" | "warning" => CheckStatus::Warn,
                        _ => CheckStatus::Fail,
                    };

                    let err_code = values.iter().nth(1).and_then(|v| match v {
                        Value::String(s) => s.to_str().ok().map(|st| st.to_string()),
                        _ => None,
                    });

                    let mut params = HashMap::new();
                    if let Some(Value::Table(tbl)) = values.iter().nth(2) {
                        for pair in tbl.clone().pairs::<String, Value>().flatten() {
                            let (k, v) = pair;
                            let val_str = match v {
                                Value::String(s) => {
                                    s.to_str().ok().map(|b| b.to_string()).unwrap_or_default()
                                }
                                Value::Integer(i) => i.to_string(),
                                Value::Number(n) => n.to_string(),
                                Value::Boolean(b) => b.to_string(),
                                _ => String::new(),
                            };
                            params.insert(k, val_str);
                        }
                    }

                    let raw_msg = err_code.as_ref().and_then(|ec| {
                        locales
                            .get(&code)
                            .and_then(|l| l.messages.get(ec))
                            .or_else(|| rule.messages.get(ec))
                    });

                    let detail = if let Some(msg_template) = raw_msg {
                        interpolate_message(msg_template, &params)
                    } else {
                        locales
                            .get(&code)
                            .and_then(|l| l.description.clone())
                            .unwrap_or_else(|| rule.description.clone())
                    };

                    checks.push(AuditCheck {
                        code: code.clone(),
                        title,
                        detail,
                        status,
                    });
                } else {
                    checks.push(AuditCheck {
                        code: code.clone(),
                        title,
                        detail: "Retorno inválido do script Lua (esperado boolean)".to_string(),
                        status: CheckStatus::Fail,
                    });
                }
            }
            Err(e) => {
                checks.push(AuditCheck {
                    code: code.clone(),
                    title,
                    detail: format!("Erro de execução no script Lua: {}", e),
                    status: CheckStatus::Fail,
                });
            }
        }
    }

    checks
}
