macro_rules! fmt_impl {
    ($tr:ident, $ty:ty) => {
        impl $tr for $ty {
            fn fmt(&self, f: &mut Formatter<'_>) -> Result {
                $tr::fmt(&BytesRef(self.as_ref()), f)
            }
        }
    };
}

mod debug;
mod hex;

use core::fmt::{Alignment, Formatter, Result, Write};

/// `BytesRef` is not a part of public API of bytes crate.
struct BytesRef<'a>(&'a [u8]);

/// Writes content of `content_len` columns, honoring the formatter's
/// width, fill and alignment. `default_align` is used when the format
/// string does not specify an alignment.
fn pad(
    f: &mut Formatter<'_>,
    content_len: usize,
    default_align: Alignment,
    write_content: impl FnOnce(&mut Formatter<'_>) -> Result,
) -> Result {
    let width = f.width().unwrap_or(0);
    if width <= content_len {
        return write_content(f);
    }
    let padding = width - content_len;
    let (left, right) = match f.align().unwrap_or(default_align) {
        Alignment::Left => (0, padding),
        Alignment::Right => (padding, 0),
        Alignment::Center => (padding / 2, padding - padding / 2),
    };
    for _ in 0..left {
        f.write_char(f.fill())?;
    }
    write_content(f)?;
    for _ in 0..right {
        f.write_char(f.fill())?;
    }
    Ok(())
}
