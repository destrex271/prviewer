use crate::{AppError, AppResult};

#[derive(Debug, Clone)]
pub(crate) struct ParsedDiff {
    pub(crate) files: Vec<FileDiff>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DiffLineKind {
    Addition,
    Deletion,
    Context,
    Hunk,
    FileHeader,
    Metadata,
}

#[derive(Debug, Clone)]
pub(crate) struct DiffLine {
    pub(crate) kind: DiffLineKind,
    pub(crate) old_line: Option<u32>,
    pub(crate) new_line: Option<u32>,
    pub(crate) text: String,
}

#[derive(Debug, Clone)]
pub(crate) struct FileDiff {
    pub(crate) old_path: String,
    pub(crate) new_path: String,
    pub(crate) display_path: String,
    pub(crate) additions: usize,
    pub(crate) deletions: usize,
    pub(crate) lines: Vec<DiffLine>,
}

impl FileDiff {
    fn new_from_git_header(line: &str) -> Self {
        let (old_path, new_path) = parse_diff_git_paths(line)
            .unwrap_or_else(|| ("unknown".to_string(), "unknown".to_string()));
        let display_path = if new_path == "/dev/null" {
            old_path.clone()
        } else {
            new_path.clone()
        };

        Self {
            old_path,
            new_path,
            display_path,
            additions: 0,
            deletions: 0,
            lines: Vec::new(),
        }
    }
}

pub(crate) fn parse_repo_data(raw_patch: &str) -> AppResult<ParsedDiff> {
    let files = parse_unified_diff(raw_patch);

    if files.is_empty() && raw_patch.trim().is_empty() {
        return Err(AppError(
            "the selected diff is empty; nothing to render".to_string(),
        ));
    }

    Ok(ParsedDiff { files })
}

fn parse_unified_diff(diff: &str) -> Vec<FileDiff> {
    let mut files = Vec::new();
    let mut current: Option<FileDiff> = None;
    let mut old_line: Option<u32> = None;
    let mut new_line: Option<u32> = None;

    for raw_line in diff.lines() {
        if raw_line.starts_with("diff --git ") {
            if let Some(file) = current.take() {
                files.push(file);
            }

            let mut file = FileDiff::new_from_git_header(raw_line);
            file.lines.push(DiffLine {
                kind: DiffLineKind::FileHeader,
                old_line: None,
                new_line: None,
                text: raw_line.to_string(),
            });
            current = Some(file);
            old_line = None;
            new_line = None;
            continue;
        }

        let Some(file) = current.as_mut() else {
            continue;
        };

        if raw_line.starts_with("--- ") {
            file.old_path = clean_diff_path(raw_line.trim_start_matches("--- ").trim());
        } else if raw_line.starts_with("+++ ") {
            file.new_path = clean_diff_path(raw_line.trim_start_matches("+++ ").trim());
            file.display_path = if file.new_path == "/dev/null" {
                file.old_path.clone()
            } else {
                file.new_path.clone()
            };
        }

        if raw_line.starts_with("@@") {
            let (next_old, next_new) = parse_hunk_header(raw_line);
            old_line = next_old;
            new_line = next_new;
            file.lines.push(DiffLine {
                kind: DiffLineKind::Hunk,
                old_line: None,
                new_line: None,
                text: raw_line.to_string(),
            });
            continue;
        }

        let (kind, rendered_old, rendered_new) = match raw_line.as_bytes().first().copied() {
            Some(b'+') if !raw_line.starts_with("+++") => {
                let line_no = new_line;
                if let Some(value) = new_line.as_mut() {
                    *value += 1;
                }
                file.additions += 1;
                (DiffLineKind::Addition, None, line_no)
            }
            Some(b'-') if !raw_line.starts_with("---") => {
                let line_no = old_line;
                if let Some(value) = old_line.as_mut() {
                    *value += 1;
                }
                file.deletions += 1;
                (DiffLineKind::Deletion, line_no, None)
            }
            Some(b' ') => {
                let old_no = old_line;
                let new_no = new_line;
                if let Some(value) = old_line.as_mut() {
                    *value += 1;
                }
                if let Some(value) = new_line.as_mut() {
                    *value += 1;
                }
                (DiffLineKind::Context, old_no, new_no)
            }
            _ => (DiffLineKind::Metadata, None, None),
        };

        file.lines.push(DiffLine {
            kind,
            old_line: rendered_old,
            new_line: rendered_new,
            text: raw_line.to_string(),
        });
    }

    if let Some(file) = current {
        files.push(file);
    }

    files
}

fn parse_diff_git_paths(line: &str) -> Option<(String, String)> {
    let rest = line.strip_prefix("diff --git ")?;
    let parts = split_shellish(rest);
    if parts.len() < 2 {
        return None;
    }

    Some((clean_diff_path(&parts[0]), clean_diff_path(&parts[1])))
}

fn clean_diff_path(path: &str) -> String {
    let path = unquote_git_path(path);
    path.strip_prefix("a/")
        .or_else(|| path.strip_prefix("b/"))
        .unwrap_or(&path)
        .to_string()
}

fn unquote_git_path(input: &str) -> String {
    let trimmed = input.trim();
    if !(trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2) {
        return trimmed.to_string();
    }

    let mut output = String::new();
    let mut chars = trimmed[1..trimmed.len() - 1].chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('n') => output.push('\n'),
                Some('t') => output.push('\t'),
                Some('r') => output.push('\r'),
                Some('"') => output.push('"'),
                Some('\\') => output.push('\\'),
                Some(other) => output.push(other),
                None => output.push('\\'),
            }
        } else {
            output.push(ch);
        }
    }

    output
}

fn split_shellish(input: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut escaping = false;

    for ch in input.chars() {
        if escaping {
            current.push('\\');
            current.push(ch);
            escaping = false;
            continue;
        }

        match ch {
            '\\' if in_quotes => escaping = true,
            '"' => {
                current.push(ch);
                in_quotes = !in_quotes;
            }
            ch if ch.is_whitespace() && !in_quotes => {
                if !current.is_empty() {
                    parts.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(ch),
        }
    }

    if escaping {
        current.push('\\');
    }
    if !current.is_empty() {
        parts.push(current);
    }

    parts
}

fn parse_hunk_header(line: &str) -> (Option<u32>, Option<u32>) {
    let mut old_start = None;
    let mut new_start = None;

    for token in line.split_whitespace() {
        if let Some(rest) = token.strip_prefix('-') {
            old_start = parse_hunk_start(rest);
        } else if let Some(rest) = token.strip_prefix('+') {
            new_start = parse_hunk_start(rest);
        }
    }

    (old_start, new_start)
}

fn parse_hunk_start(token: &str) -> Option<u32> {
    let start = token.split_once(',').map_or(token, |(start, _)| start);
    start.parse::<u32>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_file_counts_and_line_numbers() {
        let diff = "\
diff --git a/src/main.rs b/src/main.rs
index 1111111..2222222 100644
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,4 @@
 fn main() {
-    println!(\"old\");
+    println!(\"new\");
+    println!(\"more\");
 }
";

        let parsed = parse_repo_data(diff).unwrap();
        let files = parsed.files;
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].display_path, "src/main.rs");
        assert_eq!(files[0].additions, 2);
        assert_eq!(files[0].deletions, 1);

        let deletion = files[0]
            .lines
            .iter()
            .find(|line| line.kind == DiffLineKind::Deletion)
            .unwrap();
        assert_eq!(deletion.old_line, Some(2));
        assert_eq!(deletion.new_line, None);

        let additions: Vec<_> = files[0]
            .lines
            .iter()
            .filter(|line| line.kind == DiffLineKind::Addition)
            .collect();
        assert_eq!(additions[0].old_line, None);
        assert_eq!(additions[0].new_line, Some(2));
        assert_eq!(additions[1].new_line, Some(3));
    }

    #[test]
    fn parses_quoted_paths() {
        let line = "diff --git \"a/path with spaces.txt\" \"b/path with spaces.txt\"";
        let paths = parse_diff_git_paths(line).unwrap();
        assert_eq!(paths.0, "path with spaces.txt");
        assert_eq!(paths.1, "path with spaces.txt");
    }
}
