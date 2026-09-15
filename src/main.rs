mod config;
mod html;
mod parser;
mod repoingestion;
mod router;

use std::env;
use std::io;

#[derive(Debug)]
pub(crate) struct AppError(pub(crate) String);

impl From<io::Error> for AppError {
    fn from(err: io::Error) -> Self {
        Self(err.to_string())
    }
}

pub(crate) type AppResult<T> = Result<T, AppError>;

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {}", err.0);
        std::process::exit(1);
    }
}

fn run() -> AppResult<()> {
    let config = config::parse_args(env::args())?;
    let repo_data = repoingestion::resolve_repository_concerns(&config)?;
    let parsed_diff = parser::parse_repo_data(&repo_data.diff.patch)?;
    router::generate_output(&config, &repo_data, &parsed_diff)?;

    Ok(())
}
