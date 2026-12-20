//! UTF-16 length rules, kept free of Win32 imports so they can be tested anywhere.

/// Bytes of a UNICODE_STRING that form whole `u16` units: an odd trailing byte is not part of any unit.
pub(crate) fn whole_units(bytes: usize) -> usize {
    bytes & !1
}

/// Largest UTF-16 code unit count `<= max_units` that does not split a surrogate pair.
pub fn prefix_len(s: &str, max_units: usize) -> usize {
    let mut n = 0usize;
    for ch in s.chars() {
        let len = ch.len_utf16();
        if n + len > max_units {
            break;
        }
        n += len;
    }
    n
}

#[cfg(test)]
mod tests {
    use super::whole_units;

    #[test]
    fn odd_byte_lengths_keep_only_whole_units() {
        assert_eq!(whole_units(0), 0);
        assert_eq!(whole_units(2), 2);
        assert_eq!(whole_units(3), 2);
        assert_eq!(whole_units(5), 4);
        assert_eq!(whole_units(16), 16);
    }

    #[test]
    fn prefix_len_never_splits_surrogate_pairs() {
        let s = "a\u{1F600}b"; // UTF-16 units: [a, high, low, b]
        assert_eq!(super::prefix_len(s, 0), 0);
        assert_eq!(super::prefix_len(s, 1), 1);
        assert_eq!(super::prefix_len(s, 2), 1);
        assert_eq!(super::prefix_len(s, 3), 3);
        assert_eq!(super::prefix_len(s, 4), 4);
        assert_eq!(super::prefix_len(s, 10), 4);
    }
}
