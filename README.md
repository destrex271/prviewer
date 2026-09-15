# prviewer

`prviewer` is a small Rust CLI that renders a pull request or branch diff as a local HTML review page and opens it in your browser.

## Usage

```sh
cargo run -- <repo-path> <input> <target-branch>
```

`input` is first passed to `gh pr diff`, so it can be a pull request number, pull request URL, or branch name that GitHub CLI can resolve to a pull request. If no pull request exists for a branch input, `prviewer` falls back to a local `git diff <target-branch>...<input>`.

Examples:

```sh
cargo run -- ~/work/my-repo 123 main
cargo run -- ~/work/my-repo feature/my-branch main --output review.html
cargo run -- ~/work/my-repo 123 main --no-open
cargo run -- ~/work/my-repo 123 main --keep-html
```

By default the HTML file is written under your system temp directory, opened automatically, and deleted after the browser handoff. Use `--output <path>` to choose the generated file location, `--keep-html` to keep the file after opening, or `--no-open` to generate the file without opening or deleting it.

## Requirements

- Rust/Cargo
- Git
- GitHub CLI (`gh`) authenticated for the target repository
