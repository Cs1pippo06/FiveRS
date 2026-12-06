//! MessagePack, the format of event payloads, function reference arguments
//! and object results.
//!
//! Structs are written as maps with their field names, so a Lua or JS script
//! receives a table or object with the same keys. Vectors are written as the
//! extension types of the official runtimes ([`crate::types`]), function
//! references as ext 10 ([`crate::FuncRef`]).

use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::error::Result;

/// A dynamically typed MessagePack value, for arguments of any shape.
pub use rmpv::Value;

/// Encodes a value. Structs become maps keyed by field name.
pub fn pack<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>> {
    Ok(rmp_serde::to_vec_named(value)?)
}

/// Decodes a value.
pub fn unpack<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    Ok(rmp_serde::from_slice(bytes)?)
}

/// Encodes an argument list. `()` becomes an empty array rather than nil,
/// and any value that is not an array is wrapped in a one-element array, so
/// `trigger_event("x", &5)` sends the same payload as `TriggerEvent("x", 5)`.
pub fn pack_args<T: Serialize + ?Sized>(args: &T) -> Result<Vec<u8>> {
    let bytes = pack(args)?;

    match bytes.first() {
        Some(0xC0) => Ok(vec![0x90]),
        Some(0x90..=0x9F | 0xDC | 0xDD) => Ok(bytes),
        _ => {
            let mut wrapped = Vec::with_capacity(bytes.len() + 1);
            wrapped.push(0x91);
            wrapped.extend_from_slice(&bytes);
            Ok(wrapped)
        }
    }
}

/// Converts any serializable value to a [`Value`].
pub fn to_value<T: Serialize + ?Sized>(value: &T) -> Result<Value> {
    unpack(&pack(value)?)
}

/// Converts a [`Value`] to a typed value.
pub fn from_value<T: DeserializeOwned>(value: Value) -> Result<T> {
    Ok(rmpv::ext::from_value(value)?)
}

/// Decodes an argument array into its elements. A payload that is nil or
/// not an array gives an empty list or a single element, as the Lua runtime
/// would see it.
pub(crate) fn unpack_args(bytes: &[u8]) -> Result<Vec<Value>> {
    if bytes.is_empty() {
        return Ok(Vec::new());
    }

    Ok(match unpack::<Value>(bytes)? {
        Value::Array(values) => values,
        Value::Nil => Vec::new(),
        other => vec![other],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::vector3;
    use serde::Deserialize;

    #[derive(Serialize, Deserialize, Debug, PartialEq)]
    struct Player {
        name: String,
        score: i32,
    }

    #[test]
    fn structs_are_maps() {
        let bytes = pack(&Player {
            name: "a".into(),
            score: 3,
        })
        .unwrap();
        // fixmap with two entries, first key "name".
        assert_eq!(&bytes[..6], &[0x82, 0xA4, b'n', b'a', b'm', b'e']);
        let back: Player = unpack(&bytes).unwrap();
        assert_eq!(back.score, 3);
    }

    #[test]
    fn args() {
        assert_eq!(pack_args(&()).unwrap(), vec![0x90]);
        assert_eq!(pack_args(&5).unwrap(), vec![0x91, 5]);
        assert_eq!(pack_args(&(1, "x")).unwrap(), vec![0x92, 1, 0xA1, b'x']);
        assert_eq!(pack_args(&vec![1, 2]).unwrap(), vec![0x92, 1, 2]);
        assert_eq!(pack_args(&(5,)).unwrap(), vec![0x91, 5]);

        assert_eq!(unpack_args(&[]).unwrap(), Vec::<Value>::new());
        assert_eq!(unpack_args(&[0xC0]).unwrap(), Vec::<Value>::new());
        assert_eq!(unpack_args(&[7]).unwrap(), vec![Value::from(7)]);
        assert_eq!(
            unpack_args(&[0x92, 1, 0xC3]).unwrap(),
            vec![Value::from(1), Value::from(true)]
        );
    }

    #[test]
    fn values() {
        let v = to_value(&(vector3(1.0, 2.0, 3.0), "s")).unwrap();
        let Value::Array(items) = &v else {
            panic!("{v:?}")
        };
        assert!(matches!(&items[0], Value::Ext(21, bytes) if bytes.len() == 12));
        let (back, s): (crate::types::Vector3, String) = from_value(v).unwrap();
        assert_eq!(back, vector3(1.0, 2.0, 3.0));
        assert_eq!(s, "s");
    }
}
