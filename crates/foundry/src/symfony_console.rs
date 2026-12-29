//! Port of the function `runCommand()`: runs a console command without
//! interaction.
//!
//! PHP gives it the application of the kernel. The port gives it the command
//! itself, in an application of its own, so an application need not register
//! the command.
//!
//! Upstream: zenstruck/foundry src/symfony_console.php

#![expect(clippy::doc_markdown, reason = "the name of the upstream file")]

use php2rs_compatibility_tools::value::Thrown;
use symfony_console::application::Application;
use symfony_console::command::command::Command;
use symfony_console::exception::{ConsoleError, Result as ConsoleResult};
use symfony_console::input::input::Input;
use symfony_console::output::output::BufferedOutput;

/// `runCommand($application, $command)`.
///
/// # Errors
///
/// A `RuntimeException` with the output when the command fails.
pub fn run_command(command: ConsoleResult<Command>, line: &str) -> Result<(), Thrown> {
    let mut output = BufferedOutput::new(None, false, None);
    let exit = run(command, line, &mut output).map_err(ConsoleError::into_thrown)?;
    if exit == 0 {
        return Ok(());
    }
    Err(Thrown::new(
        "RuntimeException",
        format!("Error running \"{line}\": {}", output.fetch()),
        0,
    ))
}

fn run(
    command: ConsoleResult<Command>,
    line: &str,
    output: &mut BufferedOutput,
) -> ConsoleResult<i64> {
    let mut application = Application::new("UNKNOWN", "UNKNOWN");
    application.set_auto_exit(false);
    application.add_command(command?)?;
    application.run(
        &mut Input::string(&format!("{line} --no-interaction"))?,
        output,
    )
}

#[cfg(test)]
mod tests {
    #![expect(
        clippy::disallowed_types,
        reason = "the console shares the code of a command"
    )]

    use std::sync::Arc;

    use symfony_console::command::command::{Code, CodeFn};

    use super::*;

    /// A command that prints a line and returns `exit`.
    fn command(exit: i64) -> ConsoleResult<Command> {
        let code: CodeFn = Arc::new(move |_input, output| {
            output.writeln("the output")?;
            Ok(exit)
        });
        let mut command = Command::new(Some("app:test"), None)?;
        command.set_code(Code::Closure(code));
        Ok(command)
    }

    #[test]
    fn a_command_that_fails_gives_its_output() {
        assert_eq!(Ok(()), run_command(command(0), "app:test"));

        let error = run_command(command(1), "app:test").unwrap_err();
        assert_eq!("RuntimeException", error.class);
        assert_eq!(
            "Error running \"app:test\": the output\n",
            error.message.to_string().replace("\r\n", "\n")
        );
    }
}
