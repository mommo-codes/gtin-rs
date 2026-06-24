//! Input cleaning and the internal left-padding helper.

/// Strip every non-digit character from `input`, preserving leading zeros.
///
/// Returns an empty `String` if the input contains no digits. Operates on
/// Unicode scalar values, so any non-ASCII characters are simply skipped;
/// only ASCII `0`–`9` are kept.
///
/// ```
/// use gtin::clean;
/// assert_eq!(clean("7-350 053.850.019"), "7350053850019");
/// assert_eq!(clean("EAN: 7350053850019"), "7350053850019");
/// assert_eq!(clean("00045716239"), "00045716239"); // leading zeros preserved
/// assert_eq!(clean("abc"), "");
/// assert_eq!(clean(""), "");
/// ```
#[must_use]
pub fn clean(input: &str) -> String {
    input.chars().filter(char::is_ascii_digit).collect()
}

/// Right-align a digit string within `target_len`, padding on the left with
/// `'0'`. If `digits` is longer than `target_len`, only the first
/// `target_len` characters are kept (mirrors the C `pad_left` helper).
///
/// This is a crate-internal helper; it assumes `digits` is already cleaned.
#[must_use]
pub(crate) fn pad_left(digits: &str, target_len: usize) -> String {
    let len = digits.len();
    if len == target_len {
        digits.to_string()
    } else if len > target_len {
        digits[..target_len].to_string()
    } else {
        let mut out = String::with_capacity(target_len);
        for _ in 0..(target_len - len) {
            out.push('0');
        }
        out.push_str(digits);
        out
    }
}
