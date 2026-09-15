# prviewer

`prviewer` renders a GitHub pull request or local branch diff as a dark-mode HTML review page. Optimal for when you don't want to raise a PR and simply want to analyze the diffs committed by your agents.

## Usage

```sh
cargo run -- <repo-path> <input> <target-branch>
```

Examples:

```sh
cargo run -- ~/work/my-repo 123 main
cargo run -- ~/work/my-repo feature/my-branch main --output review.html
cargo run -- ~/work/my-repo 123 main --no-open
cargo run -- ~/work/my-repo 123 main --keep-html
```

The input is compared with the target branch using `git diff <target-branch>...<input>`.

By default, the HTML file is opened in your browser and deleted after handoff. Use `--keep-html` to retain it or `--no-open` to only generate it.




## Requirements

- Rust/Cargo
- Git

## License

MIT. See [LICENSE](LICENSE).
