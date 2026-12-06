//! Local time of the server machine.
//!
//! WebAssembly clocks only give UTC. These functions give the time zone of
//! the machine the server runs on, daylight saving time included, as Lua's
//! `os.date` and JavaScript's `Date` use it.
//!
//! ```no_run
//! // 2024-07-01 12:00:00 UTC, seen as local time.
//! let utc = 1_719_835_200;
//! let local = utc + i64::from(fivers::time::local_offset(utc));
//! ```

/// The offset of local time from UTC in seconds at `unix_seconds` (seconds
/// since 1970 UTC): 3600 for UTC+1, 7200 for UTC+2 in summer.
///
/// Outside the server, in unit tests, local time is UTC and the offset 0.
pub fn local_offset(unix_seconds: i64) -> i32 {
    // SAFETY: no pointer arguments.
    unsafe { fivers_sys::local_offset(unix_seconds) }
}

/// The UTC time, in seconds since 1970, of a local wall-clock time given
/// in seconds since 1970 as if it were UTC, as JavaScript's `Date` reads
/// `"2024-07-01 12:00:00"`.
///
/// A wall-clock time skipped or repeated when the clocks change resolves to
/// one of the two offsets around it.
pub fn local_to_unix(local_seconds: i64) -> i64 {
    let guess = local_seconds - i64::from(local_offset(local_seconds));
    local_seconds - i64::from(local_offset(guess))
}

#[cfg(test)]
mod tests {
    #[test]
    fn utc_outside_the_server() {
        assert_eq!(super::local_offset(1_719_835_200), 0);
        assert_eq!(super::local_to_unix(1_719_835_200), 1_719_835_200);
    }
}
