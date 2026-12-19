//! Decoding and field visiting for the packed saved-game records.
//!
//! [`Decode`] reads a value from little-endian bytes. [`Visit`] walks every leaf field with its path
//! (`relation_array[2].status`), so that two saves can be compared field by field.

use std::fmt;

/// A fixed-size value stored little-endian with no padding (`#pragma pack(1)`).
pub trait Decode: Sized {
    const SIZE: usize;
    /// Decode from the start of `b`. The caller guarantees `b.len() >= SIZE`.
    fn decode(b: &[u8]) -> Self;
}

macro_rules! decode_prim {
    ($($t:ty),*) => {$(
        impl Decode for $t {
            const SIZE: usize = size_of::<$t>();
            fn decode(b: &[u8]) -> Self {
                let mut a = [0u8; size_of::<$t>()];
                a.copy_from_slice(&b[..size_of::<$t>()]);
                <$t>::from_le_bytes(a)
            }
        }
    )*};
}
decode_prim!(i8, u8, i16, u16, i32, u32, f32);

impl<T: Decode, const N: usize> Decode for [T; N] {
    const SIZE: usize = T::SIZE * N;
    fn decode(b: &[u8]) -> Self {
        std::array::from_fn(|i| T::decode(&b[i * T::SIZE..]))
    }
}

/// One leaf value. Floats keep their bit pattern, so a NaN compares equal to the same NaN.
#[derive(Debug, Clone, Copy)]
pub enum Value {
    I8(i8),
    U8(u8),
    I16(i16),
    U16(u16),
    I32(i32),
    U32(u32),
    F32(f32),
}

impl Value {
    /// The raw bits, zero-extended: equal bits mean equal values.
    pub fn bits(self) -> u32 {
        match self {
            Value::I8(v) => v as u8 as u32,
            Value::U8(v) => v as u32,
            Value::I16(v) => v as u16 as u32,
            Value::U16(v) => v as u32,
            Value::I32(v) => v as u32,
            Value::U32(v) => v,
            Value::F32(v) => v.to_bits(),
        }
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other) && self.bits() == other.bits()
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::I8(v) => write!(f, "{v}"),
            Value::U8(v) => write!(f, "{v}"),
            Value::I16(v) => write!(f, "{v}"),
            Value::U16(v) => write!(f, "{v}"),
            Value::I32(v) => write!(f, "{v}"),
            Value::U32(v) => write!(f, "{v}"),
            Value::F32(v) => write!(f, "{v:?} ({:#010x})", v.to_bits()),
        }
    }
}

/// The path of the field being visited, built up as the walk goes down.
#[derive(Debug, Default, Clone)]
pub struct FieldPath(String);

impl FieldPath {
    pub fn new(root: &str) -> Self {
        Self(root.to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Visit `v` as the member `name` of the current path.
    pub fn field<V: Visit + ?Sized>(&mut self, name: &str, v: &V, f: &mut dyn FnMut(&FieldPath, Value)) {
        let len = self.0.len();
        if !self.0.is_empty() {
            self.0.push('.');
        }
        self.0.push_str(name);
        v.visit(self, f);
        self.0.truncate(len);
    }

    /// Visit `v` as the object with record number `recno` (`[#12]`).
    pub fn recno<V: Visit + ?Sized>(&mut self, recno: usize, v: &V, f: &mut dyn FnMut(&FieldPath, Value)) {
        let len = self.0.len();
        self.0.push_str(&format!("[#{recno}]"));
        v.visit(self, f);
        self.0.truncate(len);
    }

    /// Visit `v` as element `i` of the current path.
    pub fn index<V: Visit + ?Sized>(&mut self, i: usize, v: &V, f: &mut dyn FnMut(&FieldPath, Value)) {
        let len = self.0.len();
        self.0.push_str(&format!("[{i}]"));
        v.visit(self, f);
        self.0.truncate(len);
    }
}

impl fmt::Display for FieldPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Walk every leaf field.
pub trait Visit {
    fn visit(&self, p: &mut FieldPath, f: &mut dyn FnMut(&FieldPath, Value));
}

macro_rules! visit_prim {
    ($($t:ty => $v:ident),*) => {$(
        impl Visit for $t {
            fn visit(&self, p: &mut FieldPath, f: &mut dyn FnMut(&FieldPath, Value)) {
                f(p, Value::$v(*self));
            }
        }
    )*};
}
visit_prim!(i8 => I8, u8 => U8, i16 => I16, u16 => U16, i32 => I32, u32 => U32, f32 => F32);

impl<T: Visit, const N: usize> Visit for [T; N] {
    fn visit(&self, p: &mut FieldPath, f: &mut dyn FnMut(&FieldPath, Value)) {
        self.as_slice().visit(p, f);
    }
}

impl<T: Visit> Visit for [T] {
    fn visit(&self, p: &mut FieldPath, f: &mut dyn FnMut(&FieldPath, Value)) {
        for (i, v) in self.iter().enumerate() {
            p.index(i, v, f);
        }
    }
}

impl<T: Visit> Visit for Vec<T> {
    fn visit(&self, p: &mut FieldPath, f: &mut dyn FnMut(&FieldPath, Value)) {
        self.as_slice().visit(p, f);
    }
}

/// `None` visits nothing; compare presence through a count or flag field next to it.
impl<T: Visit> Visit for Option<T> {
    fn visit(&self, p: &mut FieldPath, f: &mut dyn FnMut(&FieldPath, Value)) {
        if let Some(v) = self {
            v.visit(p, f);
        }
    }
}

/// Collect every leaf field of `v` as `(path, value)`.
pub fn fields_of<V: Visit + ?Sized>(root: &str, v: &V) -> Vec<(String, Value)> {
    let mut out = Vec::new();
    v.visit(&mut FieldPath::new(root), &mut |p, val| out.push((p.to_string(), val)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_little_endian_arrays() {
        let b = [1u8, 0, 0xff, 0xff, 0, 0, 0x80, 0x3f];
        assert_eq!(<[i16; 2]>::decode(&b), [1, -1]);
        assert_eq!(f32::decode(&b[4..]), 1.0);
        assert_eq!(<[[u8; 2]; 2] as Decode>::SIZE, 4);
    }

    #[test]
    fn visits_with_paths() {
        let v = vec![[1i8, 2], [3, 4]];
        let got = fields_of("a", &v);
        assert_eq!(got[3].0, "a[1][1]");
        assert_eq!(got[3].1, Value::I8(4));
    }

    #[test]
    fn nan_equals_same_bits() {
        assert_eq!(Value::F32(f32::NAN), Value::F32(f32::NAN));
        assert_ne!(Value::F32(0.0), Value::F32(-0.0));
        assert_ne!(Value::I16(1), Value::U16(1));
    }
}
