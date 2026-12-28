//! What a cartridge packs besides its program, one custom section each:
//! files named `res:PATH`, and libraries named `lib:NAME`.

use std::collections::HashMap;

pub const RESOURCE_PREFIX: &str = "res:";
pub const LIBRARY_PREFIX: &str = "lib:";

pub fn resources(wasm: &[u8]) -> HashMap<String, Vec<u8>> {
    packed(wasm, RESOURCE_PREFIX).map(|(path, content)| (path.to_owned(), content.to_vec())).collect()
}

/// Lists the custom sections with this prefix. Malformed sections end the list: the
/// WebAssembly engine has already validated the module at this point.
pub fn packed<'a>(wasm: &'a [u8], prefix: &str) -> impl Iterator<Item = (&'a str, &'a [u8])> {
    let mut rest = wasm.get(8..).unwrap_or_default();
    std::iter::from_fn(move || {
        let (id, body, next) = section(rest)?;
        rest = next;
        Some((id, body))
    })
    .filter(|(id, _)| *id == 0)
    .filter_map(move |(_, body)| {
        let (name, content) = named(body)?;
        Some((name.strip_prefix(prefix)?, content))
    })
}

fn section(bytes: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let (&id, rest) = bytes.split_first()?;
    let (size, rest) = leb(rest)?;
    let (body, next) = rest.split_at_checked(size)?;
    Some((id, body, next))
}

fn named(body: &[u8]) -> Option<(&str, &[u8])> {
    let (len, rest) = leb(body)?;
    let (name, content) = rest.split_at_checked(len)?;
    Some((std::str::from_utf8(name).ok()?, content))
}

fn leb(bytes: &[u8]) -> Option<(usize, &[u8])> {
    let mut value = 0u64;
    for (index, &byte) in bytes.iter().enumerate().take(5) {
        value |= u64::from(byte & 0x7f) << (index * 7);
        if byte & 0x80 == 0 {
            return Some((value as usize, &bytes[index + 1..]));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_files_and_survives_truncation() {
        let mut wasm = b"\0asm\x01\0\0\0".to_vec();
        wasm.extend(b"\x00\x04\x03abc"); // unrelated custom section
        wasm.extend(b"\x00\x0b\x08res:a.ts");
        wasm.extend(b"hi");
        assert_eq!(resources(&wasm)["a.ts"], b"hi");
        for end in 0..wasm.len() {
            resources(&wasm[..end]);
        }
    }
}
