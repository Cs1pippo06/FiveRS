//! Argument conversions of the native wrappers, matching what the Lua
//! runtime accepts for each parameter type.

use std::borrow::Cow;

/// Jenkins one-at-a-time hash of the lowercase string, the hash of
/// `GetHashKey` and of the `` `name` `` literals of Lua.
pub const fn joaat(name: &str) -> u32 {
    let bytes = name.as_bytes();
    let mut hash: u32 = 0;
    let mut i = 0;

    while i < bytes.len() {
        hash = hash.wrapping_add(bytes[i].to_ascii_lowercase() as u32);
        hash = hash.wrapping_add(hash << 10);
        hash ^= hash >> 6;
        i += 1;
    }

    hash = hash.wrapping_add(hash << 3);
    hash ^= hash >> 11;
    hash.wrapping_add(hash << 15)
}

/// A `Hash` parameter: a number, or a name that is hashed with [`joaat`].
pub trait HashArg {
    fn to_hash(&self) -> u32;
}

impl HashArg for u32 {
    fn to_hash(&self) -> u32 {
        *self
    }
}

impl HashArg for i32 {
    fn to_hash(&self) -> u32 {
        *self as u32
    }
}

impl HashArg for i64 {
    fn to_hash(&self) -> u32 {
        *self as u32
    }
}

impl HashArg for str {
    fn to_hash(&self) -> u32 {
        joaat(self)
    }
}

impl HashArg for String {
    fn to_hash(&self) -> u32 {
        joaat(self)
    }
}

impl<T: HashArg + ?Sized> HashArg for &T {
    fn to_hash(&self) -> u32 {
        (**self).to_hash()
    }
}

/// A string parameter (`char*`, and `Player` on the server, where players
/// are named by their id as a string). Numbers are converted with their
/// decimal text, as Lua's `tostring`, except `0`, which is sent as nil like
/// the Lua wrappers do; `None` is sent as nil too. The text `"0"` is sent as
/// it is.
pub trait StrArg {
    fn to_str_arg(&self) -> Option<Cow<'_, str>>;
}

impl StrArg for str {
    fn to_str_arg(&self) -> Option<Cow<'_, str>> {
        Some(Cow::Borrowed(self))
    }
}

impl StrArg for String {
    fn to_str_arg(&self) -> Option<Cow<'_, str>> {
        Some(Cow::Borrowed(self))
    }
}

impl StrArg for Cow<'_, str> {
    fn to_str_arg(&self) -> Option<Cow<'_, str>> {
        Some(Cow::Borrowed(self))
    }
}

macro_rules! str_arg_number {
    ($($t:ty),*) => {$(
        impl StrArg for $t {
            fn to_str_arg(&self) -> Option<Cow<'_, str>> {
                // The Lua wrappers send the number 0 as nil.
                (*self != 0).then(|| Cow::Owned(self.to_string()))
            }
        }
    )*};
}

str_arg_number!(i8, i16, i32, i64, u8, u16, u32, u64, usize, isize);

impl<T: StrArg> StrArg for Option<T> {
    fn to_str_arg(&self) -> Option<Cow<'_, str>> {
        self.as_ref().and_then(StrArg::to_str_arg)
    }
}

impl<T: StrArg + ?Sized> StrArg for &T {
    fn to_str_arg(&self) -> Option<Cow<'_, str>> {
        (**self).to_str_arg()
    }
}

/// A function parameter: a [`crate::Callback`] made by this script, a
/// [`crate::FuncRef`] received from another one, or the canonical reference
/// string itself.
pub trait FuncArg {
    fn to_ref_string(&self) -> Cow<'_, str>;
}

impl FuncArg for str {
    fn to_ref_string(&self) -> Cow<'_, str> {
        Cow::Borrowed(self)
    }
}

impl FuncArg for String {
    fn to_ref_string(&self) -> Cow<'_, str> {
        Cow::Borrowed(self)
    }
}

impl<T: FuncArg + ?Sized> FuncArg for &T {
    fn to_ref_string(&self) -> Cow<'_, str> {
        (**self).to_ref_string()
    }
}

/// An entity parameter (`Entity`, `Ped`, `Vehicle` or `Object` in the
/// declarations): a script handle as a number, or an [`Entity`](crate::Entity),
/// [`Ped`](crate::Ped), [`Vehicle`](crate::Vehicle) or
/// [`Object`](crate::Object).
pub trait EntityArg {
    fn to_handle(&self) -> i32;
}

impl EntityArg for i32 {
    fn to_handle(&self) -> i32 {
        *self
    }
}

impl<T: EntityArg + ?Sized> EntityArg for &T {
    fn to_handle(&self) -> i32 {
        (**self).to_handle()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes() {
        // Values of GetHashKey.
        assert_eq!(joaat("adder"), 0xB779A091);
        assert_eq!(joaat("ADDER"), 0xB779A091);
        assert_eq!(joaat(""), 0);
        assert_eq!("adder".to_hash(), 0xB779A091);
        assert_eq!(String::from("Adder").to_hash(), 0xB779A091);
        assert_eq!((-1i32).to_hash(), 0xFFFF_FFFF);
        const H: u32 = joaat("t20");
        assert_eq!(H, 0x6322B39A);
    }

    #[test]
    fn strings() {
        assert_eq!("a".to_str_arg().as_deref(), Some("a"));
        assert_eq!(12.to_str_arg().as_deref(), Some("12"));
        assert_eq!((-1i32).to_str_arg().as_deref(), Some("-1"));
        assert_eq!(0.to_str_arg(), None);
        assert_eq!(0u64.to_str_arg(), None);
        assert_eq!("0".to_str_arg().as_deref(), Some("0"));
        assert_eq!(None::<&str>.to_str_arg(), None);
        assert_eq!(Some(String::from("b")).to_str_arg().as_deref(), Some("b"));
        assert_eq!((&&"c").to_str_arg().as_deref(), Some("c"));
    }

    #[test]
    fn entities() {
        assert_eq!(131073.to_handle(), 131073);
        assert_eq!((&&7).to_handle(), 7);
    }
}
