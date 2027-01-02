#![forbid(unsafe_code)]

use std::{env, io, process::ExitCode};

use palestre::vm::Vm;

fn main() -> ExitCode {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    let mut vm = Vm::new();
    match palestre::cli::run(&args, Some(&mut vm), &mut io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
