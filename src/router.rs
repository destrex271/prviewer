use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::config::Config;
use crate::html;
use crate::parser::ParsedDiff;
use crate::repoingestion::RepoData;
use crate::{AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutputFormat {
    Html,
}

pub(crate) fn generate_output(
    config: &Config,
    repo_data: &RepoData,
    parsed_diff: &ParsedDiff,
) -> AppResult<()> {
    match resolve_output_format(config) {
        OutputFormat::Html => generate_html(config, repo_data, parsed_diff),
    }
}

fn resolve_output_format(_config: &Config) -> OutputFormat {
    OutputFormat::Html
}

fn generate_html(config: &Config, repo_data: &RepoData, parsed_diff: &ParsedDiff) -> AppResult<()> {
    let output_path = config.output_path.clone().unwrap_or_else(|| {
        default_output_path(&repo_data.repo_root, &config.input, &config.target_branch)
    });

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let rendered = html::render(config, repo_data, parsed_diff);
    fs::write(&output_path, rendered)?;

    println!("Wrote {}", output_path.display());

    if !config.no_open {
        open_in_browser(&output_path)?;
        println!("Opened in browser");
        if !config.keep_html {
            std::thread::sleep(Duration::from_secs(2));
            fs::remove_file(&output_path)?;
            println!("Deleted {}", output_path.display());
        }
    }

    Ok(())
}

fn default_output_path(repo_root: &Path, input: &str, target_branch: &str) -> PathBuf {
    let repo_name = repo_root
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or("repo");
    let file_name = format!(
        "{}-{}-to-{}.html",
        sanitize_file_component(repo_name),
        sanitize_file_component(input),
        sanitize_file_component(target_branch)
    );
    env::temp_dir().join("prviewer").join(file_name)
}

fn sanitize_file_component(input: &str) -> String {
    let sanitized: String = input
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-') {
                ch
            } else {
                '-'
            }
        })
        .collect();

    let trimmed = sanitized.trim_matches('-');
    if trimmed.is_empty() {
        "diff".to_string()
    } else {
        trimmed.to_string()
    }
}

fn open_in_browser(path: &Path) -> AppResult<()> {
    let status = if cfg!(target_os = "macos") {
        Command::new("open").arg(path).stdin(Stdio::null()).status()
    } else if cfg!(target_os = "windows") {
        Command::new("cmd")
            .args(["/C", "start", ""])
            .arg(path)
            .stdin(Stdio::null())
            .status()
    } else {
        Command::new("xdg-open")
            .arg(path)
            .stdin(Stdio::null())
            .status()
    }
    .map_err(|err| AppError(format!("failed to open browser: {err}")))?;

    if status.success() {
        Ok(())
    } else {
        Err(AppError(format!(
            "browser opener exited with status {status}; HTML is at {}",
            path.display()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_html() {
        let config = Config {
            repo_path: PathBuf::from("/repo"),
            input: "feature".to_string(),
            target_branch: "main".to_string(),
            output_path: None,
            no_open: true,
            keep_html: false,
        };

        assert_eq!(resolve_output_format(&config), OutputFormat::Html);
    }
}
