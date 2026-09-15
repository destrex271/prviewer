use std::path::{Path, PathBuf};
use std::process::Command;

use crate::config::Config;
use crate::{AppError, AppResult};

#[derive(Debug, Clone)]
pub(crate) struct RepoData {
    pub(crate) repo_root: PathBuf,
    pub(crate) diff: DiffResult,
}

#[derive(Debug, Clone)]
pub(crate) struct DiffResult {
    pub(crate) patch: String,
    pub(crate) base: String,
    pub(crate) head: String,
}

pub(crate) fn resolve_repository_concerns(config: &Config) -> AppResult<RepoData> {
    let repo_root = resolve_repo_root(&config.repo_path)?;
    let diff = resolve_diff(&repo_root, &config.target_branch, &config.input)?;
    Ok(RepoData { repo_root, diff })
}

pub(crate) fn resolve_repo_root(path: &Path) -> AppResult<PathBuf> {
    let output = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|err| AppError(format!("failed to run git: {err}")))?;

    if !output.status.success() {
        return Err(AppError(format!(
            "`{}` is not a readable git repository:\n{}",
            path.display(),
            stderr_text(&output.stderr)
        )));
    }

    let root = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if root.is_empty() {
        return Err(AppError("git did not return a repository root".to_string()));
    }

    Ok(PathBuf::from(root))
}

pub(crate) fn resolve_diff(
    repo_root: &Path,
    target_branch: &str,
    input: &str,
) -> AppResult<DiffResult> {
    let base = resolve_git_revision(repo_root, target_branch)?;
    let head = resolve_git_revision(repo_root, input)?;
    let range = format!("{base}...{head}");

    let output = Command::new("git")
        .current_dir(repo_root)
        .args([
            "diff",
            "--patch",
            "--no-color",
            "--find-renames",
            &range,
            "--",
        ])
        .output()
        .map_err(|err| AppError(format!("failed to run git diff: {err}")))?;

    if !output.status.success() {
        return Err(AppError(format!(
            "`git diff --patch --no-color --find-renames {range} --` failed in `{}`:\n{}",
            repo_root.display(),
            stderr_text(&output.stderr)
        )));
    }

    Ok(DiffResult {
        patch: String::from_utf8_lossy(&output.stdout).into_owned(),
        base,
        head,
    })
}

fn resolve_git_revision(repo_root: &Path, revision: &str) -> AppResult<String> {
    let candidates = [
        revision.to_string(),
        format!("origin/{revision}"),
        format!("upstream/{revision}"),
    ];

    for candidate in candidates {
        let commitish = format!("{candidate}^{{commit}}");
        let output = Command::new("git")
            .current_dir(repo_root)
            .args(["rev-parse", "--verify", "--quiet", &commitish])
            .output()
            .map_err(|err| AppError(format!("failed to run git rev-parse: {err}")))?;

        if output.status.success() {
            return Ok(candidate);
        }
    }

    Err(AppError(format!(
        "`{revision}` is not a local git ref, origin ref, or upstream ref"
    )))
}

fn stderr_text(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes).trim().to_string();
    if text.is_empty() {
        "no stderr output".to_string()
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn resolve_diff_compares_target_and_branch() {
        let repo = temp_repo_path("branch-diff");
        fs::create_dir_all(&repo).unwrap();

        run_git(&repo, &["init", "-b", "main"]);
        run_git(&repo, &["config", "user.email", "prviewer@example.test"]);
        run_git(&repo, &["config", "user.name", "PR Viewer"]);
        fs::write(repo.join("file.txt"), "one\n").unwrap();
        run_git(&repo, &["add", "file.txt"]);
        run_git(&repo, &["commit", "-m", "initial"]);

        run_git(&repo, &["checkout", "-b", "feature"]);
        fs::write(repo.join("file.txt"), "one\ntwo\n").unwrap();
        run_git(&repo, &["add", "file.txt"]);
        run_git(&repo, &["commit", "-m", "feature"]);

        let diff = resolve_diff(&repo, "main", "feature").unwrap();
        assert_eq!(diff.base, "main");
        assert_eq!(diff.head, "feature");
        assert!(diff.patch.contains("diff --git a/file.txt b/file.txt"));
        assert!(diff.patch.contains("+two"));

        let _ = fs::remove_dir_all(repo);
    }

    fn temp_repo_path(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        env::temp_dir().join(format!(
            "prviewer-test-{name}-{}-{nanos}",
            std::process::id()
        ))
    }

    fn run_git(repo: &Path, args: &[&str]) {
        let output = Command::new("git")
            .current_dir(repo)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {:?} failed\nstdout:\n{}\nstderr:\n{}",
            args,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
