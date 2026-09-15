use std::path::PathBuf;

use crate::{AppError, AppResult};

const HELP: &str = r#"prviewer

Generate a local HTML webview from a git branch diff.

USAGE:
    prviewer <repo-path> <input> <target-branch> [OPTIONS]

ARGUMENTS:
    <repo-path>       Path to a local git repository
    <input>           Local branch/ref to compare
    <target-branch>   Target/base branch name used for local branch diffs

OPTIONS:
    -o, --output <path>   Write HTML to this path instead of a temp file
        --no-open         Generate the file without opening a browser
        --keep-html       Keep the HTML file after opening it
    -h, --help            Show this help
    -V, --version         Show version

EXAMPLES:
    prviewer ~/work/my-repo 123 main
    prviewer ~/work/my-repo feature/my-branch main --output review.html
"#;

#[derive(Debug, Clone)]
pub(crate) struct Config {
    pub(crate) repo_path: PathBuf,
    pub(crate) input: String,
    pub(crate) target_branch: String,
    pub(crate) output_path: Option<PathBuf>,
    pub(crate) no_open: bool,
    pub(crate) keep_html: bool,
}

pub(crate) fn parse_args<I>(args: I) -> AppResult<Config>
where
    I: IntoIterator<Item = String>,
{
    let mut args = args.into_iter();
    let _program = args.next();

    let mut positionals = Vec::new();
    let mut output_path = None;
    let mut no_open = false;
    let mut keep_html = false;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("{HELP}");
                std::process::exit(0);
            }
            "-V" | "--version" => {
                println!("prviewer {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            "--no-open" => no_open = true,
            "--keep-html" => keep_html = true,
            "-o" | "--output" => {
                let value = args
                    .next()
                    .ok_or_else(|| AppError("missing path after --output".to_string()))?;
                output_path = Some(PathBuf::from(value));
            }
            _ if arg.starts_with("--output=") => {
                let value = arg.trim_start_matches("--output=");
                if value.is_empty() {
                    return Err(AppError("missing path after --output=".to_string()));
                }
                output_path = Some(PathBuf::from(value));
            }
            _ if arg.starts_with('-') => {
                return Err(AppError(format!("unknown option `{arg}`\n\n{HELP}")));
            }
            _ => positionals.push(arg),
        }
    }

    if positionals.len() != 3 {
        return Err(AppError(format!(
            "expected <repo-path> <input> <target-branch>, got {} argument(s)\n\n{HELP}",
            positionals.len()
        )));
    }

    Ok(Config {
        repo_path: PathBuf::from(&positionals[0]),
        input: positionals[1].clone(),
        target_branch: positionals[2].clone(),
        output_path,
        no_open,
        keep_html,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_required_args() {
        let config = parse_args([
            "prviewer".to_string(),
            "/repo".to_string(),
            "feature".to_string(),
            "main".to_string(),
        ])
        .unwrap();

        assert_eq!(config.repo_path, PathBuf::from("/repo"));
        assert_eq!(config.input, "feature");
        assert_eq!(config.target_branch, "main");
        assert_eq!(config.output_path, None);
        assert!(!config.no_open);
        assert!(!config.keep_html);
    }

    #[test]
    fn parses_optional_args() {
        let config = parse_args([
            "prviewer".to_string(),
            "/repo".to_string(),
            "123".to_string(),
            "master".to_string(),
            "--no-open".to_string(),
            "--keep-html".to_string(),
            "--output=review.html".to_string(),
        ])
        .unwrap();

        assert_eq!(config.output_path, Some(PathBuf::from("review.html")));
        assert!(config.no_open);
        assert!(config.keep_html);
    }
}
