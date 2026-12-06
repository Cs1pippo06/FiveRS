//! Resource KVP: values the server keeps for each resource, across
//! restarts, as `SetResourceKvp` and `GetResourceKvpString` in Lua.
//!
//! Values are read and written with the natives, which only reach the KVP
//! of the current resource:
//!
//! ```ignore
//! use fivers::natives::server::*;
//!
//! set_resource_kvp("shop:owner", "anna");
//! set_resource_kvp_int("shop:stock", 12);
//! let owner = get_resource_kvp_string("shop:owner"); // Some("anna")
//! let stock = get_resource_kvp_int("shop:stock"); // 12, 0 when missing
//! delete_resource_kvp("shop:owner");
//! ```
//!
//! [`keys`] lists the keys with a prefix, which in Lua takes
//! `StartFindKvp`, `FindKvp` and `EndFindKvp`.

use crate::error::Result;
use crate::native::{NativeCall, ResultKind};

/// The keys of the current resource that start with `prefix`, `""` for
/// all of them, in the order of the database.
pub fn keys(prefix: &str) -> Result<Vec<String>> {
    // START_FIND_KVP
    let handle = NativeCall::new()
        .str(prefix)
        .invoke(0xDD379006, ResultKind::Int)?
        .int(0);
    let mut keys = Vec::new();
    let found = loop {
        // FIND_KVP
        match NativeCall::new()
            .int(i64::from(handle))
            .invoke(0xBD7BEBC5, ResultKind::String)
        {
            Ok(results) => match results.string() {
                Some(key) => keys.push(key),
                None => break Ok(keys),
            },
            Err(error) => break Err(error),
        }
    };
    // END_FIND_KVP, also after an error.
    NativeCall::new()
        .int(i64::from(handle))
        .invoke(0xB3210203, ResultKind::Void)?;
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;

    #[test]
    fn needs_the_host() {
        assert!(matches!(keys("shop:"), Err(Error::Abi { .. })));
    }
}
