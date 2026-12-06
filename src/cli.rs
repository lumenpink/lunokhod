use crate::engine::{
    create_lua_environment, load_locales_from_repo, load_rules_from_repo, CheckStatus,
};
use clap::{Parser, Subcommand};
use mlua::Value;
use std::path::{Path, PathBuf};

#[derive(Parser, Debug)]
#[command(
    name = "lunokhod",
    author = "Lumen Pink",
    version,
    about = "Motor de Execução Lua e Auditoria de Regras GOST (lk)"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,

    /// Caminho do diretório raiz do repositório a auditar
    #[arg(short, long, global = true, default_value = ".")]
    pub dir: PathBuf,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Executa a auditoria completa de regras declaradas em rules.toml
    Check {
        /// Idioma dos laudos e mensagens
        #[arg(short, long, default_value = "pt-br")]
        lang: String,
        /// Escopo de regras a avaliar (project, post-build, commit-msg, pre-push, git-history)
        #[arg(short, long)]
        scope: Option<String>,
        /// Modo estrito: qualquer advertência (WARN) é considerada falha (código 1)
        #[arg(long, default_value_t = false)]
        strict: bool,
        /// Emite saída em formato JSON estruturado
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Valida a sintaxe e integridade das regras em rules.toml
    Test,
    /// Executa script ou expressão isolada com acesso aos primitivos gost.*
    Eval {
        /// Expressão Lua a executar (ex.: "return gost.file_exists('Cargo.toml')")
        script: String,
    },
}

pub fn run_eval(root: &Path, script: &str) -> Result<String, String> {
    let lua = create_lua_environment(root).map_err(|e| e.to_string())?;
    let val: Value = lua.load(script).eval().map_err(|e| e.to_string())?;
    match val {
        Value::Nil => Ok("nil".to_string()),
        Value::Boolean(b) => Ok(b.to_string()),
        Value::Integer(i) => Ok(i.to_string()),
        Value::Number(n) => Ok(n.to_string()),
        Value::String(s) => Ok(s.to_str().map(|b| b.to_string()).unwrap_or_default()),
        _ => Ok(format!("{:?}", val)),
    }
}

pub fn run_test(root: &Path) -> Result<(), String> {
    let rules = load_rules_from_repo(root);
    let _locales = load_locales_from_repo(root, "pt-br");
    let lua = create_lua_environment(root).map_err(|e| e.to_string())?;

    for (code, rule) in rules {
        lua.load(&rule.script)
            .into_function()
            .map_err(|e| format!("Erro de sintaxe na regra {}: {}", code, e))?;
    }
    Ok(())
}

pub fn run_check(
    root: &Path,
    lang: &str,
    scope: Option<&str>,
    strict: bool,
    json_output: bool,
) -> i32 {
    let disabled = crate::engine::load_disabled_rules_from_config(root);
    let checks = crate::engine::evaluate_lua_rules_for_scope(root, &disabled, lang, scope);
    let mut has_failure = false;

    if json_output {
        #[derive(serde::Serialize)]
        struct JsonCheck<'a> {
            code: &'a str,
            title: &'a str,
            status: &'static str,
            detail: &'a str,
        }
        let items: Vec<JsonCheck> = checks
            .iter()
            .map(|c| {
                let status_str = match c.status {
                    CheckStatus::Pass => "PASS",
                    CheckStatus::Fail => {
                        has_failure = true;
                        "FAIL"
                    }
                    CheckStatus::Warn => {
                        if strict {
                            has_failure = true;
                        }
                        "WARN"
                    }
                    CheckStatus::Skip => "SKIP",
                };
                JsonCheck {
                    code: &c.code,
                    title: &c.title,
                    status: status_str,
                    detail: &c.detail,
                }
            })
            .collect();

        if let Ok(json) = serde_json::to_string_pretty(&items) {
            println!("{}", json);
        }
    } else {
        println!("★ [LUNOKHOD] Auditoria de Regras GOST");
        for c in &checks {
            let mark = match c.status {
                CheckStatus::Pass => "✓ PASS",
                CheckStatus::Fail => {
                    has_failure = true;
                    "✗ FAIL"
                }
                CheckStatus::Warn => {
                    if strict {
                        has_failure = true;
                    }
                    "! WARN"
                }
                CheckStatus::Skip => "- SKIP",
            };
            println!("  [{}] {} — {}", mark, c.code, c.title);
            if c.status == CheckStatus::Fail || c.status == CheckStatus::Warn {
                println!("         {}", c.detail);
            }
        }
    }

    if has_failure {
        1
    } else {
        0
    }
}

pub fn main_cli() {
    let cli = Cli::parse();
    let root = &cli.dir;

    match cli.command.unwrap_or(Commands::Check {
        lang: "pt-br".to_string(),
        scope: None,
        strict: false,
        json: false,
    }) {
        Commands::Check {
            lang,
            scope,
            strict,
            json,
        } => {
            let code = run_check(root, &lang, scope.as_deref(), strict, json);
            std::process::exit(code);
        }
        Commands::Test => match run_test(root) {
            Ok(_) => {
                println!("✓ [LUNOKHOD] Todas as regras e sintaxes Lua validadas com sucesso.");
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("✗ [LUNOKHOD] Falha na validação de regras: {}", e);
                std::process::exit(1);
            }
        },
        Commands::Eval { script } => match run_eval(root, &script) {
            Ok(out) => {
                println!("{}", out);
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("✗ [LUNOKHOD] Erro de execução: {}", e);
                std::process::exit(1);
            }
        },
    }
}
