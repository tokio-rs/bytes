use core::fmt::{Alignment, Formatter, LowerHex, Result, UpperHex};

use super::{pad, BytesRef};
use crate::{Bytes, BytesMut};

impl LowerHex for BytesRef<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        pad(f, self.0.len() * 2, Alignment::Right, |f| {
            for &b in self.0 {
                write!(f, "{:02x}", b)?;
            }
            Ok(())
        })
    }
}

impl UpperHex for BytesRef<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        pad(f, self.0.len() * 2, Alignment::Right, |f| {
            for &b in self.0 {
                write!(f, "{:02X}", b)?;
            }
            Ok(())
        })
    }
}

fmt_impl!(LowerHex, Bytes);
fmt_impl!(LowerHex, BytesMut);
fmt_impl!(UpperHex, Bytes);
fmt_impl!(UpperHex, BytesMut);
