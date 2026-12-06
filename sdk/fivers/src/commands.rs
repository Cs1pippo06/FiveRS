//! Console and chat commands, like `RegisterCommand`.
//!
//! ```ignore
//! use fivers::prelude::*;
//!
//! commands::register_command("hello", false, |source: i32, args: Vec<String>| {
//!     println!("{source} said hello with {args:?}");
//! })?;
//! ```

use std::future::Future;

use crate::error::Result;
use crate::handler::{Handler, IntoReturn};
use crate::native::{NativeCall, ResultKind};
use crate::refs::Callback;

const REGISTER_COMMAND: u64 = 0x5fa79b0f;
const EXECUTE_COMMAND: u64 = 0x561c060b;

/// Registers a command, like `RegisterCommand(name, handler, restricted)`.
///
/// The handler receives the arguments of the Lua handler, in order:
/// `source: i32` (the player id, 0 for the server console),
/// `args: Vec<String>` (the words after the command) and `raw: String` (the
/// whole command line). It may take only the first ones. A `restricted`
/// command needs the `command.<name>` ace.
///
/// A handler that returns an `Err` is reported as a script error. The
/// handler lives as long as the script, as in Lua: registering the same name
/// again replaces it in the host but does not free the old one.
#[doc(alias = "RegisterCommand")]
pub fn register_command<Args, R, H>(name: &str, restricted: bool, handler: H) -> Result<Callback>
where
    H: Handler<Args, R>,
    R: IntoReturn,
{
    register(name, restricted, Callback::new(handler))
}

/// Registers a command whose handler is async. The host does not wait for
/// it: the command ends when the handler first waits.
#[doc(alias = "RegisterCommand")]
pub fn register_command_async<Args, Fut, H>(
    name: &str,
    restricted: bool,
    handler: H,
) -> Result<Callback>
where
    H: Handler<Args, Fut>,
    Fut: Future + 'static,
    Fut::Output: IntoReturn,
{
    register(name, restricted, Callback::new_async(handler))
}

/// Runs one console command, like `ExecuteCommand(command)`. It runs
/// before the call returns, with the permissions of the principal
/// `resource.<name>` of this resource.
#[doc(alias = "ExecuteCommand")]
pub fn execute_command(command: &str) -> Result<()> {
    NativeCall::new()
        .str(command)
        .invoke(EXECUTE_COMMAND, ResultKind::Void)?;
    Ok(())
}

fn register(name: &str, restricted: bool, callback: Callback) -> Result<Callback> {
    // The host keeps the reference string without taking a reference, so
    // the entry is never released.
    NativeCall::new()
        .str(name)
        .str(callback.ref_string())
        .bool(restricted)
        .invoke(REGISTER_COMMAND, ResultKind::Void)?;
    Ok(callback)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Error;
    use crate::refs::{ref_count, FuncRef};
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn handler_arguments() {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = seen.clone();
        let callback = Callback::new(move |source: i32, args: Vec<String>, raw: String| {
            sink.borrow_mut()
                .push(format!("{source}|{}|{raw}", args.join(",")));
        });

        let func = FuncRef::from_ref_string(callback.ref_string());
        func.invoke(&(3, ["a", "b"], "cmd a b")).unwrap();
        // A handler that takes fewer parameters ignores the rest.
        let short = Callback::new(|source: i32| -> std::result::Result<(), String> {
            if source == 0 {
                Err("console".into())
            } else {
                Ok(())
            }
        });
        FuncRef::from_ref_string(short.ref_string())
            .invoke(&(1, Vec::<String>::new(), "x"))
            .unwrap();

        assert_eq!(seen.borrow().as_slice(), ["3|a,b|cmd a b"]);
    }

    #[test]
    fn registration_needs_the_host() {
        let before = ref_count();
        let err = register_command("t_cmd", false, |_: i32| ()).unwrap_err();
        assert!(
            matches!(
                err,
                Error::Abi {
                    code: fivers_sys::ERR_STATE,
                    ..
                }
            ),
            "{err}"
        );
        // The entry stays, as the host may already hold the reference.
        assert_eq!(ref_count(), before + 1);

        let err = execute_command("say hi").unwrap_err();
        assert!(
            matches!(
                err,
                Error::Abi {
                    code: fivers_sys::ERR_STATE,
                    ..
                }
            ),
            "{err}"
        );
    }
}
