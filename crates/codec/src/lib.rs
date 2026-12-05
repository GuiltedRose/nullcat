//! Fixed-width canonical binary building blocks.
#![forbid(unsafe_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Truncated,
    TrailingBytes,
}

pub struct Reader<'a> {
    remaining: &'a [u8],
}

impl<'a> Reader<'a> {
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self { remaining: bytes }
    }

    pub fn read<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        let (field, remaining) = self
            .remaining
            .split_first_chunk::<N>()
            .ok_or(Error::Truncated)?;
        self.remaining = remaining;
        Ok(*field)
    }

    pub fn finish(self) -> Result<(), Error> {
        if self.remaining.is_empty() {
            Ok(())
        } else {
            Err(Error::TrailingBytes)
        }
    }
}

macro_rules! integer {
    ($ty:ty, $read:ident, $write:ident) => {
        impl Reader<'_> {
            pub fn $read(&mut self) -> Result<$ty, Error> {
                Ok(<$ty>::from_le_bytes(self.read()?))
            }
        }

        pub fn $write(out: &mut Vec<u8>, value: $ty) {
            out.extend_from_slice(&value.to_le_bytes());
        }
    };
}

integer!(u16, read_u16, write_u16);
integer!(u32, read_u32, write_u32);
integer!(u64, read_u64, write_u64);
integer!(u128, read_u128, write_u128);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_width_order_and_input_consumption() {
        let mut bytes = Vec::new();
        write_u16(&mut bytes, 0x1234);
        write_u32(&mut bytes, 0x0102_0304);
        assert_eq!(bytes, [0x34, 0x12, 4, 3, 2, 1]);
        let mut reader = Reader::new(&bytes);
        assert_eq!(reader.read_u64(), Err(Error::Truncated));
        assert_eq!(reader.read_u16(), Ok(0x1234));
        assert_eq!(reader.read_u32(), Ok(0x0102_0304));
        assert_eq!(reader.finish(), Ok(()));
        assert_eq!(Reader::new(&bytes).finish(), Err(Error::TrailingBytes));
    }
}
