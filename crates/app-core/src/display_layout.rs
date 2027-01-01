//! How a kept display is laid out: the names of its fields and variants and the kinds of its numbers, as a hash. Its
//! file (bincode) holds none of them, so another build that renamed, moved or retyped something would read other
//! values, not an error.

use serde::Serialize;
use serde_json::ser::Formatter;
use std::io::{self, Write};

/// `value`'s layout (None: JSON can't write it, so its layout stays unknown).
pub(crate) fn layout_of(value: &impl Serialize) -> Option<[u8; 32]> {
    let mut h = blake3::Hasher::new();
    {
        let mut w = io::BufWriter::with_capacity(1 << 16, &mut h);
        value.serialize(&mut serde_json::Serializer::with_formatter(&mut w, Names::default())).ok()?;
        w.flush().ok()?;
    }
    Some(*h.finalize().as_bytes())
}

/// Writes the names as they are, and a run of numbers of one kind as that kind, once.
#[derive(Default)]
struct Names {
    run: Option<u8>,
}

impl Names {
    fn number<W: ?Sized + Write>(&mut self, w: &mut W, kind: u8) -> io::Result<()> {
        if self.run.replace(kind) == Some(kind) {
            return Ok(());
        }
        w.write_all(&[kind])
    }
}

macro_rules! numbers {
    ($($name:ident: $t:ty = $kind:literal),* $(,)?) => {
        $(fn $name<W: ?Sized + Write>(&mut self, w: &mut W, _: $t) -> io::Result<()> {
            self.number(w, $kind)
        })*
    };
}

impl Formatter for Names {
    numbers! {
        write_bool: bool = b'b', write_i8: i8 = b'1', write_i16: i16 = b'2', write_i32: i32 = b'3', write_i64: i64 = b'4',
        write_u8: u8 = b'5', write_u16: u16 = b'6', write_u32: u32 = b'7', write_u64: u64 = b'8', write_f32: f32 = b'f',
        write_f64: f64 = b'd',
    }

    fn write_null<W: ?Sized + Write>(&mut self, _: &mut W) -> io::Result<()> {
        Ok(())
    }

    fn write_byte_array<W: ?Sized + Write>(&mut self, w: &mut W, _: &[u8]) -> io::Result<()> {
        self.number(w, b'5')
    }

    fn begin_string<W: ?Sized + Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.run = None;
        w.write_all(b"\"")
    }

    fn begin_array<W: ?Sized + Write>(&mut self, _: &mut W) -> io::Result<()> {
        Ok(())
    }

    fn end_array<W: ?Sized + Write>(&mut self, _: &mut W) -> io::Result<()> {
        Ok(())
    }

    fn begin_array_value<W: ?Sized + Write>(&mut self, _: &mut W, _: bool) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::layout_of;
    use serde::Serialize;

    /// The values don't count, the names, their order and the kinds of numbers do.
    #[test]
    fn a_layout_is_its_names_and_kinds() {
        #[derive(Serialize)]
        struct A {
            width: f32,
            count: u32,
        }
        #[derive(Serialize)]
        struct Renamed {
            height: f32,
            count: u32,
        }
        #[derive(Serialize)]
        struct Retyped {
            width: u32,
            count: f32,
        }
        #[derive(Serialize)]
        enum Kind {
            Solid,
            Surface,
        }
        let a = |width, count| layout_of(&vec![A { width, count }]).unwrap();
        assert_eq!(a(1.0, 2), a(f32::MIN_POSITIVE, 77));
        assert_ne!(Some(a(1.0, 2)), layout_of(&vec![Renamed { height: 1.0, count: 2 }]));
        assert_ne!(Some(a(1.0, 2)), layout_of(&vec![Retyped { width: 1, count: 2.0 }]));
        assert_ne!(layout_of(&Kind::Solid), layout_of(&Kind::Surface));
        assert_eq!(layout_of(&std::collections::BTreeMap::from([((1, 2), 3)])), None, "not JSON's");
    }
}
