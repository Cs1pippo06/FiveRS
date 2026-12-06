//! Records of the [`log`] crate, printed to the server console.
//!
//! With the `log` feature (on by default) the SDK installs its logger when
//! the script starts, before `#[fivers::main]`, with the level
//! [`LevelFilter::Info`]. Records go to the console channel of the resource,
//! as `print` does in Lua:
//!
//! ```text
//! [INFO  my_script] shop opened
//! [WARN  my_script::shop] no stock for bread
//! ```
//!
//! Warnings are yellow and errors red. [`set_level`] changes the level.
//! The `tracing` crate reaches the console too: with its `log` feature,
//! events are passed to `log` while no tracing subscriber is set.
//!
//! A script that wants its own logger turns the `log` feature off.

use std::fmt::Write as _;

use log::{Level, LevelFilter, Log, Metadata, Record};

struct ConsoleLogger;

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
static LOGGER: ConsoleLogger = ConsoleLogger;

impl Log for ConsoleLogger {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.level() <= log::max_level()
    }

    fn log(&self, record: &Record<'_>) {
        if self.enabled(record.metadata()) {
            write(&format(record.level(), record.target(), record.args()));
        }
    }

    fn flush(&self) {}
}

/// Installs the console logger with the level `Info`. The SDK calls it
/// when the script starts; later calls do nothing.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn install() {
    if log::set_logger(&LOGGER).is_ok() {
        log::set_max_level(LevelFilter::Info);
    }
}

/// The most detailed level printed, `Info` when the script starts.
/// [`LevelFilter::Off`] prints nothing.
pub fn set_level(level: LevelFilter) {
    log::set_max_level(level);
}

/// The text of a record: one line per line of the message, each in the
/// colour of the level.
fn format(level: Level, target: &str, message: &std::fmt::Arguments<'_>) -> String {
    let (color, reset) = match level {
        Level::Error => ("^1", "^7"),
        Level::Warn => ("^3", "^7"),
        _ => ("", ""),
    };
    let message = message.to_string();
    let mut text = String::new();
    for (i, line) in message.split('\n').enumerate() {
        if i == 0 {
            let _ = write!(text, "{color}[{level:<5} {target}] {line}{reset}");
        } else {
            let _ = write!(text, "\n{color}{line}{reset}");
        }
    }
    text.push('\n');
    text
}

#[cfg(not(test))]
fn write(text: &str) {
    use std::io::Write as _;
    // One write, so the host gets whole lines.
    let _ = std::io::stdout().lock().write_all(text.as_bytes());
}

#[cfg(test)]
fn write(text: &str) {
    tests::LOGGED.lock().unwrap().push_str(text);
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    pub(super) static LOGGED: Mutex<String> = Mutex::new(String::new());

    #[test]
    fn records_are_coloured_lines() {
        assert_eq!(
            format(Level::Info, "shop", &format_args!("opened {}", 1)),
            "[INFO  shop] opened 1\n"
        );
        assert_eq!(
            format(Level::Warn, "shop::stock", &format_args!("empty")),
            "^3[WARN  shop::stock] empty^7\n"
        );
        assert_eq!(
            format(Level::Error, "shop", &format_args!("a\nb")),
            "^1[ERROR shop] a^7\n^1b^7\n"
        );
        assert_eq!(
            format(Level::Debug, "shop", &format_args!("")),
            "[DEBUG shop] \n"
        );
    }

    // The only test that logs: the logger and the level are global.
    #[test]
    fn the_logger_prints_records_of_log_and_tracing() {
        install();
        install();
        log::info!(target: "shop", "opened");
        log::debug!(target: "shop", "hidden");
        set_level(LevelFilter::Debug);
        log::debug!(target: "shop", "shown");
        tracing::warn!(target: "shop", "from tracing {}", 2);
        set_level(LevelFilter::Off);
        log::error!(target: "shop", "off");
        set_level(LevelFilter::Info);
        assert_eq!(
            *LOGGED.lock().unwrap(),
            "[INFO  shop] opened\n[DEBUG shop] shown\n^3[WARN  shop] from tracing 2^7\n"
        );
    }
}
