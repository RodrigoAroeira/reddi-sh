use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let Ok(mut rl) = rustyline::DefaultEditor::new() else {
        return ExitCode::FAILURE;
    };
    let mut last_code = ExitCode::from(0);
    loop {
        // TODO: PS2 var?
        let line = match rl.readline("> ") {
            Ok(s) => s,
            Err(e) => {
                if matches!(e, rustyline::error::ReadlineError::Eof) {
                    break last_code;
                }
                eprintln!("{e:?}");
                continue;
            }
        };
        let mut line = line.split_whitespace();
        let Some(cmd) = line.next() else { continue };
        match Command::new(cmd)
            .args(line)
            .spawn()
            .and_then(|mut c| c.wait())
        {
            Ok(status) => last_code = ExitCode::from(status.code().unwrap_or(1) as u8),
            Err(e) => {
                eprintln!("{e:?}")
            }
        }
    }
}
