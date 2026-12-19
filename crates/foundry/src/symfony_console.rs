//! Port of `symfony_console.php`: runs a console command of the kernel.
//!
//! Upstream: zenstruck/foundry src/symfony_console.php

#![expect(clippy::doc_markdown, reason = "the name of the PHP file")]
#![expect(
    clippy::disallowed_types,
    reason = "the kernel is a shared object (Arc), as PHP shares objects"
)]

use std::sync::Arc;

use php_value::Thrown;
use symfony_console::application::Application as ConsoleApplication;
use symfony_console::exception::ConsoleError;
use symfony_console::input::input::Input;
use symfony_console::output::output::BufferedOutput;
use symfony_framework_bundle::console::Application;
use symfony_http_kernel::kernel::KernelInterface;

/// `runCommand($application, $command, $canFail)`.
///
/// # Errors
///
/// What the command throws, or a `RuntimeException` when it fails and
/// `can_fail` is not set.
pub fn run_command(
    application: &mut ConsoleApplication,
    command: &str,
    can_fail: bool,
) -> Result<(), Thrown> {
    let mut input =
        Input::string(&format!("{command} --no-interaction")).map_err(ConsoleError::into_thrown)?;
    let mut output = BufferedOutput::new(None, false, None);
    let exit = application
        .run(&mut input, &mut output)
        .map_err(ConsoleError::into_thrown)?;

    if exit != 0 && !can_fail {
        return Err(Thrown::new(
            "RuntimeException",
            format!("Error running \"{command}\": {}", output.fetch()),
            0,
        ));
    }
    Ok(())
}

/// `application($kernel)`: a console application of the kernel that does
/// not end the process.
///
/// # Errors
///
/// What the application throws.
pub fn application(kernel: &Arc<dyn KernelInterface>) -> Result<ConsoleApplication, Thrown> {
    let mut application = Application::new(Arc::clone(kernel))
        .map_err(ConsoleError::into_thrown)?
        .into_base();
    application.set_auto_exit(false);
    Ok(application)
}
