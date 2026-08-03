use blueprint_mcp::serve_stdio;
use std::process::ExitCode;

fn main() -> ExitCode {
    let root = match std::env::current_dir() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("blueprint-mcp: {error}");
            return ExitCode::FAILURE;
        }
    };
    match serve_stdio(&root) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("blueprint-mcp: {error}");
            ExitCode::FAILURE
        }
    }
}
