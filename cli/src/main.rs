use std::process::ExitCode;

use drivevault::cli::parse_args;
use drivevault::system_ops::WindowsStorageOps;
use drivevault::workflow::execute_action;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let action = match parse_args(&args) {
        Ok(a) => a,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(2);
        }
    };
    let ops = WindowsStorageOps;
    match execute_action(action, &ops) {
        Ok(code) => ExitCode::from(code.clamp(0, 255) as u8),
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(1)
        }
    }
}
