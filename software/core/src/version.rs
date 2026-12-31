//! Numbers of versions, as `0.10.2`.

use std::cmp::Ordering;

/// Three plain numbers: a version is also the name of a folder.
pub fn is_version(text: &str) -> bool {
    parts(text).len() == 3 && text.len() <= 20 && text.bytes().all(|b| b.is_ascii_digit() || b == b'.')
}

/// `0.10.2` becomes [0, 10, 2], and nothing when it is not a version.
fn parts(version: &str) -> Vec<u32> {
    version.split('.').map(|part| part.parse().ok()).collect::<Option<_>>().unwrap_or_default()
}

pub fn compare(first: &str, second: &str) -> Ordering {
    parts(first).cmp(&parts(second))
}

/// The last number adds nothing that a game can use: only the first two tell whether a console may lack something.
pub fn is_later_series(made: &str, own: &str) -> bool {
    is_version(made) && parts(made)[..2] > parts(own)[..2.min(parts(own).len())]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_as_numbers() {
        assert_eq!(compare("0.10.0", "0.9.9"), Ordering::Greater);
        assert_eq!(compare("0.1.0", "0.1.0"), Ordering::Equal);
        assert_eq!(["0.2.0", "0.1.9", "0.10.0", "1.0.0", "x", ""].map(|made| is_later_series(made, "0.1.1")), [true, false, true, true, false, false]);
    }
}
