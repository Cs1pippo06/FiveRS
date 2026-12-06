//! Vector and quaternion types, the counterparts of Lua's `vector2`,
//! `vector3`, `vector4` and `quat`.
//!
//! In MessagePack they are the extension types of the official runtimes
//! (ext 20 to 23, little-endian `f32`). Decoding also accepts an array
//! `[x, y, ...]` or a map `{x = ..., y = ...}`, as other runtimes may send
//! plain tables. With a human-readable format such as JSON they are maps.

use std::fmt;
use std::ops::{Add, AddAssign, Div, DivAssign, Index, Mul, MulAssign, Neg, Sub, SubAssign};

use serde::de::{self, Deserializer, MapAccess, SeqAccess, Visitor};
use serde::ser::{SerializeStruct, Serializer};
use serde::{Deserialize, Serialize};

/// Name rmp-serde uses for extension types.
pub(crate) const EXT_STRUCT: &str = "_ExtStruct";

macro_rules! vector_type {
    (
        $(#[$meta:meta])*
        $name:ident, $ext:expr, $expecting:literal, [$($field:ident),+], $count:literal
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct $name {
            $(pub $field: f32,)+
        }

        impl $name {
            /// All components zero.
            pub const ZERO: Self = Self { $($field: 0.0,)+ };

            /// A value from its components.
            pub const fn new($($field: f32),+) -> Self {
                Self { $($field,)+ }
            }

            /// The components as an array.
            pub fn to_array(self) -> [f32; $count] {
                [$(self.$field),+]
            }

            /// Dot product.
            pub fn dot(self, other: Self) -> f32 {
                0.0 $(+ self.$field * other.$field)+
            }

            /// Euclidean length.
            pub fn length(self) -> f32 {
                self.dot(self).sqrt()
            }

            /// The value scaled to length 1, or zero when the length is zero.
            pub fn normalize(self) -> Self {
                let length = self.length();

                if length == 0.0 {
                    Self::ZERO
                } else {
                    self / length
                }
            }

            fn to_ext_bytes(self) -> [u8; $count * 4] {
                let mut bytes = [0u8; $count * 4];
                for (chunk, value) in bytes.chunks_exact_mut(4).zip(self.to_array()) {
                    chunk.copy_from_slice(&value.to_le_bytes());
                }
                bytes
            }

            fn from_ext_bytes(bytes: &[u8]) -> Option<Self> {
                if bytes.len() < $count * 4 {
                    return None;
                }

                let mut values = [0f32; $count];
                for (value, chunk) in values.iter_mut().zip(bytes.chunks_exact(4)) {
                    *value = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                }

                let [$($field),+] = values;
                Some(Self { $($field,)+ })
            }
        }

        impl From<[f32; $count]> for $name {
            fn from(values: [f32; $count]) -> Self {
                let [$($field),+] = values;
                Self { $($field,)+ }
            }
        }

        impl From<$name> for [f32; $count] {
            fn from(value: $name) -> Self {
                value.to_array()
            }
        }

        impl Index<usize> for $name {
            type Output = f32;

            fn index(&self, index: usize) -> &f32 {
                [$(&self.$field),+][index]
            }
        }

        impl Add for $name {
            type Output = Self;
            fn add(self, o: Self) -> Self { Self { $($field: self.$field + o.$field,)+ } }
        }

        impl Sub for $name {
            type Output = Self;
            fn sub(self, o: Self) -> Self { Self { $($field: self.$field - o.$field,)+ } }
        }

        impl Mul for $name {
            type Output = Self;
            fn mul(self, o: Self) -> Self { Self { $($field: self.$field * o.$field,)+ } }
        }

        impl Div for $name {
            type Output = Self;
            fn div(self, o: Self) -> Self { Self { $($field: self.$field / o.$field,)+ } }
        }

        impl Mul<f32> for $name {
            type Output = Self;
            fn mul(self, s: f32) -> Self { Self { $($field: self.$field * s,)+ } }
        }

        impl Mul<$name> for f32 {
            type Output = $name;
            fn mul(self, v: $name) -> $name { v * self }
        }

        impl Div<f32> for $name {
            type Output = Self;
            fn div(self, s: f32) -> Self { Self { $($field: self.$field / s,)+ } }
        }

        impl Neg for $name {
            type Output = Self;
            fn neg(self) -> Self { Self { $($field: -self.$field,)+ } }
        }

        impl AddAssign for $name {
            fn add_assign(&mut self, o: Self) { *self = *self + o; }
        }

        impl SubAssign for $name {
            fn sub_assign(&mut self, o: Self) { *self = *self - o; }
        }

        impl MulAssign<f32> for $name {
            fn mul_assign(&mut self, s: f32) { *self = *self * s; }
        }

        impl DivAssign<f32> for $name {
            fn div_assign(&mut self, s: f32) { *self = *self / s; }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                let values = self.to_array();
                write!(f, "{}(", stringify!($name).to_ascii_lowercase())?;
                for (i, value) in values.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{value}")?;
                }
                f.write_str(")")
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                if serializer.is_human_readable() {
                    let mut s = serializer.serialize_struct(stringify!($name), $count)?;
                    $(s.serialize_field(stringify!($field), &self.$field)?;)+
                    s.end()
                } else {
                    let bytes = self.to_ext_bytes();
                    serializer.serialize_newtype_struct(
                        EXT_STRUCT,
                        &($ext, serde_bytes::Bytes::new(&bytes)),
                    )
                }
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                struct V;

                impl<'de> Visitor<'de> for V {
                    type Value = $name;

                    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                        f.write_str($expecting)
                    }

                    fn visit_newtype_struct<D: Deserializer<'de>>(
                        self,
                        d: D,
                    ) -> Result<$name, D::Error> {
                        let (tag, bytes): (i8, serde_bytes::ByteBuf) =
                            Deserialize::deserialize(d)?;

                        if tag != $ext {
                            return Err(de::Error::custom(format_args!(
                                "expected {}, found MessagePack ext type {tag}",
                                $expecting
                            )));
                        }

                        $name::from_ext_bytes(&bytes).ok_or_else(|| {
                            let expected = format!("{} bytes", $count * 4);
                            de::Error::invalid_length(bytes.len(), &expected.as_str())
                        })
                    }

                    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<$name, A::Error> {
                        let mut values = [0f32; $count];
                        for (i, value) in values.iter_mut().enumerate() {
                            *value = seq
                                .next_element()?
                                .ok_or_else(|| de::Error::invalid_length(i, &self))?;
                        }
                        // Extra components are ignored, as a Lua table would be.
                        while seq.next_element::<de::IgnoredAny>()?.is_some() {}
                        Ok($name::from(values))
                    }

                    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<$name, A::Error> {
                        $(let mut $field: Option<f32> = None;)+

                        while let Some(key) = map.next_key::<KeyName>()? {
                            match key.0.as_str() {
                                $(stringify!($field) => $field = Some(map.next_value()?),)+
                                _ => {
                                    map.next_value::<de::IgnoredAny>()?;
                                }
                            }
                        }

                        Ok($name {
                            $($field: $field.ok_or_else(|| de::Error::missing_field(stringify!($field)))?,)+
                        })
                    }
                }

                deserializer.deserialize_any(V)
            }
        }
    };
}

/// Map key that accepts strings and ignores anything else.
struct KeyName(String);

impl<'de> Deserialize<'de> for KeyName {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct V;

        impl<'de> Visitor<'de> for V {
            type Value = KeyName;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a map key")
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<KeyName, E> {
                Ok(KeyName(v.to_owned()))
            }

            fn visit_bytes<E: de::Error>(self, v: &[u8]) -> Result<KeyName, E> {
                Ok(KeyName(String::from_utf8_lossy(v).into_owned()))
            }

            fn visit_i64<E: de::Error>(self, _: i64) -> Result<KeyName, E> {
                Ok(KeyName(String::new()))
            }

            fn visit_u64<E: de::Error>(self, _: u64) -> Result<KeyName, E> {
                Ok(KeyName(String::new()))
            }
        }

        deserializer.deserialize_any(V)
    }
}

vector_type!(
    /// Two floats; Lua `vector2`, MessagePack ext 20.
    Vector2,
    fivers_sys::EXT_VECTOR2,
    "a vector2",
    [x, y],
    2
);

vector_type!(
    /// Three floats; Lua `vector3`, MessagePack ext 21. Also the type of
    /// natives that take or return a `Vector3`.
    Vector3,
    fivers_sys::EXT_VECTOR3,
    "a vector3",
    [x, y, z],
    3
);

vector_type!(
    /// Four floats; Lua `vector4`, MessagePack ext 22.
    Vector4,
    fivers_sys::EXT_VECTOR4,
    "a vector4",
    [x, y, z, w],
    4
);

vector_type!(
    /// A quaternion; Lua `quat`, MessagePack ext 23 with the components in the
    /// order x, y, z, w.
    Quaternion,
    fivers_sys::EXT_QUATERNION,
    "a quat",
    [x, y, z, w],
    4
);

impl Vector3 {
    /// Cross product.
    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    /// Distance to another point.
    pub fn distance(self, o: Self) -> f32 {
        (self - o).length()
    }
}

impl Quaternion {
    /// The identity rotation.
    pub const IDENTITY: Self = Self::new(0.0, 0.0, 0.0, 1.0);
}

/// Short constructor, as in Lua.
pub fn vector2(x: f32, y: f32) -> Vector2 {
    Vector2::new(x, y)
}

/// Short constructor, as in Lua.
pub fn vector3(x: f32, y: f32, z: f32) -> Vector3 {
    Vector3::new(x, y, z)
}

/// Short constructor, as in Lua.
pub fn vector4(x: f32, y: f32, z: f32, w: f32) -> Vector4 {
    Vector4::new(x, y, z, w)
}

/// Short constructor with the components in the order x, y, z, w.
pub fn quat(x: f32, y: f32, z: f32, w: f32) -> Quaternion {
    Quaternion::new(x, y, z, w)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn ext_encoding() {
        let bytes = rmp_serde::to_vec(&vector3(1.0, -2.0, 0.5)).unwrap();
        // fixext 8 is not used: 12 bytes need ext 8 (0xC7, len, type).
        let mut expected = vec![0xC7, 12, 21];
        for v in [1.0f32, -2.0, 0.5] {
            expected.extend_from_slice(&v.to_le_bytes());
        }
        assert_eq!(bytes, expected);

        let v2 = rmp_serde::to_vec(&vector2(1.0, 2.0)).unwrap();
        assert_eq!(&v2[..2], &[0xD7, 20]); // fixext 8

        let q = rmp_serde::to_vec(&quat(1.0, 2.0, 3.0, 4.0)).unwrap();
        assert_eq!(&q[..2], &[0xD8, 23]); // fixext 16
        assert_eq!(&q[2..6], &1.0f32.to_le_bytes());
        assert_eq!(&q[14..], &4.0f32.to_le_bytes());
    }

    #[test]
    fn round_trip() {
        let value = (
            vector2(1.0, 2.0),
            vector3(3.0, 4.0, 5.0),
            vector4(6.0, 7.0, 8.0, 9.0),
            quat(0.1, 0.2, 0.3, 0.4),
        );
        let bytes = rmp_serde::to_vec(&value).unwrap();
        let back: (Vector2, Vector3, Vector4, Quaternion) = rmp_serde::from_slice(&bytes).unwrap();
        assert_eq!(back, value);

        // Through rmpv::Value too, as the event arguments are decoded.
        let v: rmpv::Value = rmp_serde::from_slice(&bytes).unwrap();
        let back: (Vector2, Vector3, Vector4, Quaternion) = rmpv::ext::from_value(v).unwrap();
        assert_eq!(back, value);
    }

    #[test]
    fn plain_tables() {
        let bytes = rmp_serde::to_vec(&(1, 2.5, 3)).unwrap();
        let v: Vector3 = rmp_serde::from_slice(&bytes).unwrap();
        assert_eq!(v, vector3(1.0, 2.5, 3.0));

        let mut map = BTreeMap::new();
        map.insert("x", 1.0);
        map.insert("y", 2.0);
        map.insert("z", 3.0);
        map.insert("extra", 9.0);
        let bytes = rmp_serde::to_vec_named(&map).unwrap();
        let v: Vector3 = rmp_serde::from_slice(&bytes).unwrap();
        assert_eq!(v, vector3(1.0, 2.0, 3.0));

        let short = rmp_serde::to_vec(&(1.0, 2.0)).unwrap();
        assert!(rmp_serde::from_slice::<Vector3>(&short).is_err());
    }

    #[test]
    fn wrong_ext_type() {
        let bytes = rmp_serde::to_vec(&vector4(1.0, 2.0, 3.0, 4.0)).unwrap();
        let err = rmp_serde::from_slice::<Quaternion>(&bytes).unwrap_err();
        assert!(err.to_string().contains("ext type 22"), "{err}");
    }

    #[test]
    fn json() {
        let json = serde_json::to_string(&vector3(1.0, 2.0, 3.0)).unwrap();
        assert_eq!(json, r#"{"x":1.0,"y":2.0,"z":3.0}"#);
        let back: Vector3 = serde_json::from_str(&json).unwrap();
        assert_eq!(back, vector3(1.0, 2.0, 3.0));
    }

    #[test]
    fn math() {
        let a = vector3(1.0, 0.0, 0.0);
        let b = vector3(0.0, 1.0, 0.0);
        assert_eq!(a.cross(b), vector3(0.0, 0.0, 1.0));
        assert_eq!((a + b) * 2.0, vector3(2.0, 2.0, 0.0));
        assert_eq!(vector3(3.0, 4.0, 0.0).length(), 5.0);
        assert_eq!(vector3(0.0, 0.0, 0.0).normalize(), Vector3::ZERO);
        assert_eq!(a.distance(b), 2f32.sqrt());
        assert_eq!(vector3(1.0, 2.0, 3.0)[2], 3.0);
        assert_eq!(vector3(1.0, 2.5, 3.0).to_string(), "vector3(1, 2.5, 3)");
    }
}
