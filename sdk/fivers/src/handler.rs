//! Conversions between Rust functions and MessagePack argument lists, used
//! by event handlers, function references, exports and commands.
//!
//! A handler is any `Fn(A1, ..., An) -> R` (up to 12 parameters) whose
//! parameters implement `Deserialize`. Each parameter is decoded from the
//! argument at the same position: a missing argument is nil, so an
//! `Option<T>` parameter receives `None`, and extra arguments are ignored, as
//! with a Lua function.

use std::collections::{BTreeMap, HashMap};

use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::error::{Error, Result};
use crate::msgpack::{self, Value};
use crate::types::{Quaternion, Vector2, Vector3, Vector4};

/// A tuple decoded from an argument list.
pub trait FromArgs: Sized {
    /// Decodes the arguments. A missing element is read as nil.
    fn from_args(args: Vec<Value>) -> Result<Self>;
}

fn arg_error(index: usize, error: Error) -> Error {
    match error {
        Error::Decode(message) => Error::Decode(format!("argument {index}: {message}")),
        other => other,
    }
}

macro_rules! from_args_tuple {
    ($($name:ident),*) => {
        impl<$($name: DeserializeOwned),*> FromArgs for ($($name,)*) {
            #[allow(unused_variables, unused_mut, unused_assignments, non_snake_case)]
            fn from_args(args: Vec<Value>) -> Result<Self> {
                let mut iter = args.into_iter();
                let mut index = 0usize;
                Ok(($({
                    index += 1;
                    let value = iter.next().unwrap_or(Value::Nil);
                    msgpack::from_value::<$name>(value).map_err(|e| arg_error(index, e))?
                },)*))
            }
        }
    };
}

from_args_tuple!();
from_args_tuple!(A1);
from_args_tuple!(A1, A2);
from_args_tuple!(A1, A2, A3);
from_args_tuple!(A1, A2, A3, A4);
from_args_tuple!(A1, A2, A3, A4, A5);
from_args_tuple!(A1, A2, A3, A4, A5, A6);
from_args_tuple!(A1, A2, A3, A4, A5, A6, A7);
from_args_tuple!(A1, A2, A3, A4, A5, A6, A7, A8);
from_args_tuple!(A1, A2, A3, A4, A5, A6, A7, A8, A9);
from_args_tuple!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10);
from_args_tuple!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11);
from_args_tuple!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12);

/// A function that can be called with a MessagePack argument list. `Args`
/// is the tuple of its parameter types and only serves to tell the
/// implementations apart.
pub trait Handler<Args, R>: 'static {
    /// Decodes the arguments and calls the function.
    fn call(&self, args: Vec<Value>) -> Result<R>;
}

macro_rules! handler_fn {
    ($($name:ident),*) => {
        impl<F, R, $($name),*> Handler<($($name,)*), R> for F
        where
            F: Fn($($name),*) -> R + 'static,
            $($name: DeserializeOwned,)*
        {
            #[allow(non_snake_case)]
            fn call(&self, args: Vec<Value>) -> Result<R> {
                let ($($name,)*) = <($($name,)*) as FromArgs>::from_args(args)?;
                Ok(self($($name),*))
            }
        }
    };
}

handler_fn!();
handler_fn!(A1);
handler_fn!(A1, A2);
handler_fn!(A1, A2, A3);
handler_fn!(A1, A2, A3, A4);
handler_fn!(A1, A2, A3, A4, A5);
handler_fn!(A1, A2, A3, A4, A5, A6);
handler_fn!(A1, A2, A3, A4, A5, A6, A7);
handler_fn!(A1, A2, A3, A4, A5, A6, A7, A8);
handler_fn!(A1, A2, A3, A4, A5, A6, A7, A8, A9);
handler_fn!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10);
handler_fn!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11);
handler_fn!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12);

/// What a handler returns: the values given back to the caller of a
/// function reference or export, as a MessagePack array.
///
/// `()` returns nothing, a tuple returns several values, a `Result` returns
/// its value or fails the call with the error text. Any other serializable
/// value can be returned by wrapping it in [`Ret`].
pub trait IntoReturn {
    /// Encodes the return values, or gives the error message.
    fn into_return(self) -> Result<Vec<u8>, String>;
}

/// Returns any serializable value as a single result.
#[derive(Clone, Debug, PartialEq)]
pub struct Ret<T>(pub T);

/// Encodes one value as a one-element array. A `Vec` stays one element.
pub(crate) fn single<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, String> {
    let bytes = msgpack::pack(value).map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(bytes.len() + 1);
    out.push(0x91);
    out.extend_from_slice(&bytes);
    Ok(out)
}

impl<T: Serialize> IntoReturn for Ret<T> {
    fn into_return(self) -> Result<Vec<u8>, String> {
        single(&self.0)
    }
}

impl IntoReturn for () {
    fn into_return(self) -> Result<Vec<u8>, String> {
        Ok(vec![0x90])
    }
}

impl<T: IntoReturn, E: std::fmt::Display> IntoReturn for std::result::Result<T, E> {
    fn into_return(self) -> Result<Vec<u8>, String> {
        match self {
            Ok(value) => value.into_return(),
            Err(error) => Err(error.to_string()),
        }
    }
}

macro_rules! into_return_single {
    ($($t:ty),*) => {$(
        impl IntoReturn for $t {
            fn into_return(self) -> Result<Vec<u8>, String> {
                single(&self)
            }
        }
    )*};
}

into_return_single!(
    bool,
    i8,
    i16,
    i32,
    i64,
    u8,
    u16,
    u32,
    u64,
    isize,
    usize,
    f32,
    f64,
    String,
    &'static str,
    Value,
    Vector2,
    Vector3,
    Vector4,
    Quaternion
);

impl<T: Serialize> IntoReturn for Vec<T> {
    fn into_return(self) -> Result<Vec<u8>, String> {
        single(&self)
    }
}

impl<T: Serialize> IntoReturn for Option<T> {
    fn into_return(self) -> Result<Vec<u8>, String> {
        single(&self)
    }
}

impl<K: Serialize + Eq + std::hash::Hash, V: Serialize, S> IntoReturn for HashMap<K, V, S>
where
    HashMap<K, V, S>: Serialize,
{
    fn into_return(self) -> Result<Vec<u8>, String> {
        single(&self)
    }
}

impl<K: Serialize + Ord, V: Serialize> IntoReturn for BTreeMap<K, V> {
    fn into_return(self) -> Result<Vec<u8>, String> {
        single(&self)
    }
}

macro_rules! into_return_tuple {
    ($($name:ident),*) => {
        impl<$($name: Serialize),*> IntoReturn for ($($name,)*) {
            fn into_return(self) -> Result<Vec<u8>, String> {
                msgpack::pack(&self).map_err(|e| e.to_string())
            }
        }
    };
}

into_return_tuple!(A1, A2);
into_return_tuple!(A1, A2, A3);
into_return_tuple!(A1, A2, A3, A4);
into_return_tuple!(A1, A2, A3, A4, A5);
into_return_tuple!(A1, A2, A3, A4, A5, A6);
into_return_tuple!(A1, A2, A3, A4, A5, A6, A7);
into_return_tuple!(A1, A2, A3, A4, A5, A6, A7, A8);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::vector3;

    fn call<A, R, H: Handler<A, R>>(handler: H, args: Vec<Value>) -> Result<R> {
        handler.call(args)
    }

    #[test]
    fn decodes_arguments() {
        let sum = call(|a: i32, b: i32| a + b, vec![2.into(), 3.into()]).unwrap();
        assert_eq!(sum, 5);

        // Missing arguments are nil, extra ones are ignored.
        let r = call(
            |a: String, b: Option<i32>| format!("{a}{b:?}"),
            vec!["x".into()],
        )
        .unwrap();
        assert_eq!(r, "xNone");
        let r = call(|a: i32| a, vec![1.into(), 2.into(), 3.into()]).unwrap();
        assert_eq!(r, 1);
        call(|| (), vec![1.into()]).unwrap();

        // Integers convert to floats.
        let r = call(|a: f32| a, vec![4.into()]).unwrap();
        assert_eq!(r, 4.0);

        let v = msgpack::to_value(&vector3(1.0, 2.0, 3.0)).unwrap();
        let r = call(|p: crate::types::Vector3| p.z, vec![v]).unwrap();
        assert_eq!(r, 3.0);

        let err = call(|_a: i32, _b: i32| (), vec![1.into(), "x".into()]).unwrap_err();
        assert!(
            matches!(&err, Error::Decode(m) if m.starts_with("argument 2:")),
            "{err}"
        );
        let err = call(|_a: i32| (), vec![]).unwrap_err();
        assert!(
            matches!(&err, Error::Decode(m) if m.starts_with("argument 1:")),
            "{err}"
        );
    }

    #[test]
    fn encodes_returns() {
        assert_eq!(().into_return().unwrap(), vec![0x90]);
        assert_eq!(5.into_return().unwrap(), vec![0x91, 5]);
        assert_eq!("a".into_return().unwrap(), vec![0x91, 0xA1, b'a']);
        assert_eq!(vec![1, 2].into_return().unwrap(), vec![0x91, 0x92, 1, 2]);
        assert_eq!((1, true).into_return().unwrap(), vec![0x92, 1, 0xC3]);
        assert_eq!(None::<i32>.into_return().unwrap(), vec![0x91, 0xC0]);
        assert_eq!(Ret([1u8]).into_return().unwrap(), vec![0x91, 0x91, 1]);
        assert_eq!(Ok::<_, String>(7).into_return().unwrap(), vec![0x91, 7]);
        assert_eq!(
            Err::<i32, _>("bad").into_return().unwrap_err(),
            "bad".to_string()
        );
        let v = vector3(0.0, 0.0, 1.0).into_return().unwrap();
        assert_eq!(&v[..3], &[0x91, 0xC7, 12]);
    }
}
