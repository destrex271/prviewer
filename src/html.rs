use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::config::Config;
use crate::parser::{DiffLineKind, FileDiff, ParsedDiff};
use crate::repoingestion::RepoData;

const EMBEDDED_HTML_TEMPLATE: &str = include_str!("../templates/diff.html");

pub(crate) fn render(config: &Config, repo_data: &RepoData, parsed_diff: &ParsedDiff) -> String {
    let title = escape_html(&format!(
        "Diff: {} -> {}",
        config.input, config.target_branch
    ));
    let template = load_template();
    let body = render_body(config, repo_data, parsed_diff);

    inject_template(&template, &title, CSS, &body, JS)
}

fn load_template() -> String {
    let template_path = std::env::var_os("PRVIEWER_HTML_TEMPLATE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("templates/diff.html"));

    fs::read_to_string(template_path).unwrap_or_else(|_| EMBEDDED_HTML_TEMPLATE.to_string())
}

fn render_body(config: &Config, repo_data: &RepoData, parsed_diff: &ParsedDiff) -> String {
    let files = &parsed_diff.files;
    let total_additions: usize = files.iter().map(|file| file.additions).sum();
    let total_deletions: usize = files.iter().map(|file| file.deletions).sum();
    let generated_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs().to_string())
        .unwrap_or_else(|_| "unknown".to_string());

    let mut html = String::new();
    html.push_str("  <header class=\"topbar\">\n");
    html.push_str("    <div class=\"title-block\">\n");
    html.push_str("      <div class=\"eyebrow\">");
    html.push_str(&escape_html(&format!(
        "Local git diff: {}...{}",
        repo_data.diff.base, repo_data.diff.head
    )));
    html.push_str("</div>\n");
    html.push_str("      <h1>");
    html.push_str(&escape_html(&config.input));
    html.push_str(" <span>into</span> ");
    html.push_str(&escape_html(&config.target_branch));
    html.push_str("</h1>\n");
    html.push_str("      <div class=\"meta\">");
    html.push_str(&escape_html(&repo_data.repo_root.display().to_string()));
    html.push_str(" &middot; generated at Unix ");
    html.push_str(&escape_html(&generated_at));
    html.push_str("</div>\n");
    html.push_str("    </div>\n");
    html.push_str("    <div class=\"stats\" aria-label=\"diff summary\">\n");
    html.push_str(&format!(
        "      <div><strong>{}</strong><span>files</span></div>\n",
        files.len()
    ));
    html.push_str(&format!(
        "      <div><strong class=\"added\">+{}</strong><span>additions</span></div>\n",
        total_additions
    ));
    html.push_str(&format!(
        "      <div><strong class=\"removed\">-{}</strong><span>deletions</span></div>\n",
        total_deletions
    ));
    html.push_str("    </div>\n");
    html.push_str("  </header>\n");

    html.push_str("  <main class=\"layout\">\n");
    html.push_str("    <aside class=\"sidebar\">\n");
    html.push_str("      <div class=\"sidebar-controls\">\n");
    html.push_str("        <input id=\"fileFilter\" type=\"search\" placeholder=\"Filter files\" autocomplete=\"off\">\n");
    html.push_str("        <button id=\"expandAll\" type=\"button\">Expand</button>\n");
    html.push_str("        <button id=\"collapseAll\" type=\"button\">Collapse</button>\n");
    html.push_str("      </div>\n");
    html.push_str("      <nav class=\"file-list\" aria-label=\"changed files\">\n");
    for (idx, file) in files.iter().enumerate() {
        html.push_str(&format!(
            "        <a href=\"#file-{idx}\" data-file-link data-file-name=\"{}\"><span>{}</span><small>+{} -{}</small></a>\n",
            escape_attr(&file.display_path),
            escape_html(&file.display_path),
            file.additions,
            file.deletions
        ));
    }
    html.push_str("      </nav>\n");
    html.push_str("    </aside>\n");

    html.push_str("    <section class=\"content\">\n");
    if files.is_empty() {
        render_raw_diff(&mut html, &repo_data.diff.patch);
    } else {
        for (idx, file) in files.iter().enumerate() {
            render_file(&mut html, idx, file);
        }
    }
    html.push_str("    </section>\n");
    html.push_str("  </main>\n");
    html
}

fn inject_template(template: &str, title: &str, styles: &str, body: &str, script: &str) -> String {
    template
        .replace("{{title}}", title)
        .replace("{{styles}}", styles)
        .replace("{{body}}", body)
        .replace("{{script}}", script)
}

fn render_raw_diff(html: &mut String, raw_patch: &str) {
    html.push_str("      <article class=\"file-card\">\n");
    html.push_str("        <header class=\"file-header\"><div><h2>Raw diff</h2></div></header>\n");
    html.push_str("        <pre class=\"raw-diff\">");
    html.push_str(&escape_html(raw_patch));
    html.push_str("</pre>\n");
    html.push_str("      </article>\n");
}

fn render_file(html: &mut String, idx: usize, file: &FileDiff) {
    html.push_str(&format!(
        "      <article id=\"file-{idx}\" class=\"file-card\" data-file-card data-file-name=\"{}\">\n",
        escape_attr(&file.display_path)
    ));
    html.push_str("        <header class=\"file-header\">\n");
    html.push_str("          <div>\n");
    html.push_str("            <h2>");
    html.push_str(&escape_html(&file.display_path));
    html.push_str("</h2>\n");
    if file.old_path != file.new_path {
        html.push_str("            <p>");
        html.push_str(&escape_html(&file.old_path));
        html.push_str(" -> ");
        html.push_str(&escape_html(&file.new_path));
        html.push_str("</p>\n");
    }
    html.push_str("          </div>\n");
    html.push_str(&format!(
        "          <button type=\"button\" class=\"toggle-file\" data-toggle-file aria-expanded=\"true\">+{} -{}</button>\n",
        file.additions, file.deletions
    ));
    html.push_str("        </header>\n");
    html.push_str("        <div class=\"diff-wrap\">\n");
    html.push_str("          <table class=\"diff-table\">\n<tbody>\n");

    for line in &file.lines {
        let class_name = match line.kind {
            DiffLineKind::Addition => "addition",
            DiffLineKind::Deletion => "deletion",
            DiffLineKind::Context => "context",
            DiffLineKind::Hunk => "hunk",
            DiffLineKind::FileHeader => "file-meta",
            DiffLineKind::Metadata => "metadata",
        };

        html.push_str(&format!("            <tr class=\"{class_name}\">"));
        html.push_str("<td class=\"line-no\">");
        if let Some(line_no) = line.old_line {
            html.push_str(&line_no.to_string());
        }
        html.push_str("</td><td class=\"line-no\">");
        if let Some(line_no) = line.new_line {
            html.push_str(&line_no.to_string());
        }
        html.push_str("</td><td class=\"code\"><pre>");
        html.push_str(&escape_html(&line.text));
        html.push_str("</pre></td></tr>\n");
    }

    html.push_str("          </tbody>\n</table>\n");
    html.push_str("        </div>\n");
    html.push_str("      </article>\n");
}

fn escape_html(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '"' => output.push_str("&quot;"),
            '\'' => output.push_str("&#39;"),
            _ => output.push(ch),
        }
    }
    output
}

fn escape_attr(input: &str) -> String {
    escape_html(input)
}

const CSS: &str = r#"
:root {
  color-scheme: dark;
  --bg: #0d1117;
  --panel: #161b22;
  --panel-strong: #1f2630;
  --text: #e6edf3;
  --muted: #8b949e;
  --border: #30363d;
  --code: #d6deeb;
  --add-bg: #10261a;
  --add-border: #2ea043;
  --del-bg: #2d171a;
  --del-border: #da3633;
  --hunk-bg: #13233a;
  --hunk-text: #79c0ff;
  --meta-bg: #1b212b;
  --focus: #58a6ff;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font-family: Inter, ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
  letter-spacing: 0;
}

.topbar {
  position: sticky;
  top: 0;
  z-index: 5;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 24px;
  padding: 18px 24px;
  background: rgba(13, 17, 23, 0.96);
  border-bottom: 1px solid var(--border);
  backdrop-filter: blur(10px);
}

.eyebrow {
  color: var(--muted);
  font-size: 12px;
  font-weight: 700;
  text-transform: uppercase;
}

h1 {
  margin: 2px 0 4px;
  font-size: 24px;
  line-height: 1.2;
}

h1 span {
  color: var(--muted);
  font-weight: 500;
}

.meta {
  color: var(--muted);
  font-size: 13px;
}

.stats {
  display: grid;
  grid-template-columns: repeat(3, minmax(92px, 1fr));
  gap: 8px;
}

.stats div {
  padding: 9px 12px;
  background: var(--panel);
  border: 1px solid var(--border);
  border-radius: 8px;
}

.stats strong,
.stats span {
  display: block;
}

.stats strong {
  font-size: 18px;
}

.stats span {
  color: var(--muted);
  font-size: 12px;
}

.added {
  color: #16833b;
}

.removed {
  color: #c33636;
}

.layout {
  display: grid;
  grid-template-columns: minmax(220px, 300px) minmax(0, 1fr);
  gap: 18px;
  width: min(1680px, 100%);
  margin: 0 auto;
  padding: 18px 24px 28px;
}

.sidebar {
  position: sticky;
  top: 95px;
  align-self: start;
  max-height: calc(100vh - 116px);
  overflow: auto;
  padding: 12px;
  background: var(--panel);
  border: 1px solid var(--border);
  border-radius: 8px;
}

.sidebar-controls {
  display: grid;
  grid-template-columns: 1fr 78px 88px;
  gap: 8px;
  margin-bottom: 10px;
}

input,
button {
  min-height: 34px;
  border: 1px solid var(--border);
  border-radius: 6px;
  background: var(--panel-strong);
  color: var(--text);
  font: inherit;
  font-size: 13px;
}

input::placeholder {
  color: #6e7681;
}

input {
  min-width: 0;
  padding: 0 10px;
}

button {
  cursor: pointer;
}

button:hover {
  border-color: #6e7681;
}

input:focus,
button:focus {
  outline: 2px solid var(--focus);
  outline-offset: 1px;
}

.file-list {
  display: grid;
  gap: 4px;
}

.file-list a {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  gap: 8px;
  align-items: center;
  padding: 8px;
  color: var(--text);
  text-decoration: none;
  border-radius: 6px;
}

.file-list a:hover {
  background: var(--panel-strong);
}

.file-list span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 13px;
}

.file-list small {
  color: var(--muted);
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 12px;
}

.content {
  min-width: 0;
}

.file-card {
  overflow: hidden;
  margin-bottom: 16px;
  background: var(--panel);
  border: 1px solid var(--border);
  border-radius: 8px;
}

.file-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 12px 14px;
  border-bottom: 1px solid var(--border);
}

.file-header h2 {
  margin: 0;
  overflow-wrap: anywhere;
  font-size: 14px;
  line-height: 1.3;
}

.file-header p {
  margin: 4px 0 0;
  color: var(--muted);
  overflow-wrap: anywhere;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 12px;
}

.toggle-file {
  flex: 0 0 auto;
  min-width: 82px;
  padding: 0 10px;
  color: var(--muted);
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
}

.diff-wrap {
  overflow: auto;
}

.diff-table {
  width: 100%;
  border-collapse: collapse;
  table-layout: fixed;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, "Liberation Mono", monospace;
  font-size: 12px;
  line-height: 1.55;
}

.diff-table tr {
  border-bottom: 1px solid #222a35;
}

.diff-table tr:last-child {
  border-bottom: 0;
}

.line-no {
  width: 58px;
  padding: 0 10px;
  color: #6e7681;
  text-align: right;
  user-select: none;
  background: #111820;
  border-right: 1px solid #222a35;
}

.code {
  width: auto;
  padding: 0;
}

.code pre {
  min-width: 720px;
  margin: 0;
  padding: 0 12px;
  overflow: visible;
  color: var(--code);
  white-space: pre;
}

tr.addition .line-no,
tr.addition .code {
  background: var(--add-bg);
}

tr.addition .code {
  box-shadow: inset 3px 0 0 var(--add-border);
}

tr.deletion .line-no,
tr.deletion .code {
  background: var(--del-bg);
}

tr.deletion .code {
  box-shadow: inset 3px 0 0 var(--del-border);
}

tr.hunk .line-no,
tr.hunk .code {
  background: var(--hunk-bg);
}

tr.hunk .code pre {
  color: var(--hunk-text);
  font-weight: 700;
}

tr.metadata .line-no,
tr.metadata .code,
tr.file-meta .line-no,
tr.file-meta .code {
  background: var(--meta-bg);
}

tr.metadata .code pre,
tr.file-meta .code pre {
  color: var(--muted);
}

.raw-diff {
  margin: 0;
  padding: 16px;
  overflow: auto;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 12px;
  line-height: 1.55;
}

.is-collapsed .diff-wrap {
  display: none;
}

.is-hidden {
  display: none !important;
}

@media (max-width: 880px) {
  .topbar {
    position: static;
    display: block;
  }

  .stats {
    grid-template-columns: repeat(3, 1fr);
    margin-top: 14px;
  }

  .layout {
    display: block;
    padding: 12px;
  }

  .sidebar {
    position: static;
    max-height: none;
    margin-bottom: 12px;
  }
}
"#;

const JS: &str = r#"
const filterInput = document.querySelector('#fileFilter');
const cards = Array.from(document.querySelectorAll('[data-file-card]'));
const links = Array.from(document.querySelectorAll('[data-file-link]'));

function applyFilter() {
  const value = filterInput.value.trim().toLowerCase();
  for (const card of cards) {
    const name = card.dataset.fileName.toLowerCase();
    card.classList.toggle('is-hidden', value.length > 0 && !name.includes(value));
  }
  for (const link of links) {
    const name = link.dataset.fileName.toLowerCase();
    link.classList.toggle('is-hidden', value.length > 0 && !name.includes(value));
  }
}

filterInput?.addEventListener('input', applyFilter);

document.querySelector('#collapseAll')?.addEventListener('click', () => {
  for (const card of cards) {
    card.classList.add('is-collapsed');
    card.querySelector('[data-toggle-file]')?.setAttribute('aria-expanded', 'false');
  }
});

document.querySelector('#expandAll')?.addEventListener('click', () => {
  for (const card of cards) {
    card.classList.remove('is-collapsed');
    card.querySelector('[data-toggle-file]')?.setAttribute('aria-expanded', 'true');
  }
});

for (const button of document.querySelectorAll('[data-toggle-file]')) {
  button.addEventListener('click', () => {
    const card = button.closest('[data-file-card]');
    const collapsed = card.classList.toggle('is-collapsed');
    button.setAttribute('aria-expanded', String(!collapsed));
  });
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_html() {
        assert_eq!(
            escape_html("<script>alert('x') & more</script>"),
            "&lt;script&gt;alert(&#39;x&#39;) &amp; more&lt;/script&gt;"
        );
    }

    #[test]
    fn injects_html_template_placeholders() {
        let html = inject_template(EMBEDDED_HTML_TEMPLATE, "A", "B", "C", "D");

        assert!(html.contains("<title>A</title>"));
        assert!(html.contains("B"));
        assert!(html.contains("C"));
        assert!(html.contains("D"));
        assert!(!html.contains("{{title}}"));
        assert!(!html.contains("{{styles}}"));
        assert!(!html.contains("{{body}}"));
        assert!(!html.contains("{{script}}"));
    }
}
