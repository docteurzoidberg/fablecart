//! What a cartridge packs besides its program, one custom section each:
//! files named `res:PATH`, and libraries named `lib:NAME`.

use std::collections::HashMap;

pub const RESOURCE_PREFIX: &str = "res:";
pub const LIBRARY_PREFIX: &str = "lib:";

pub fn resources(wasm: &[u8]) -> HashMap<String, Vec<u8>> {
    packed(wasm, RESOURCE_PREFIX).map(|(path, content)| (path.to_owned(), content.to_vec())).collect()
}

/// Start of a compressed file, before its size.
const COMPRESSED: &[u8; 4] = b"FZIP";
/// All the compressed files of a cartridge together, once they are read.
const MAX_EXPANDED: usize = 64 * 1024 * 1024;

/// Makes a file smaller, for a game to publish. Only the files that the console reads by itself may be compressed.
pub fn compress(content: &[u8]) -> Vec<u8> {
    let packed = miniz_oxide::deflate::compress_to_vec(content, 9);
    [COMPRESSED, &(content.len() as u32).to_le_bytes()[..], &packed].concat()
}

/// The files that the console reads, as they were before they were compressed. A damaged one is left out.
pub fn expand(files: &mut HashMap<String, Vec<u8>>) {
    let mut left = MAX_EXPANDED;
    files.retain(|_, content| {
        let Some((size, packed)) = content.strip_prefix(COMPRESSED).and_then(|rest| rest.split_first_chunk::<4>()) else { return true };
        let size = u32::from_le_bytes(*size) as usize;
        if size > left {
            return false;
        }
        left -= size;
        match miniz_oxide::inflate::decompress_to_vec_with_limit(packed, size) {
            Ok(read) if read.len() == size => {
                *content = read;
                true
            }
            _ => false,
        }
    });
}

fn write_size(mut value: usize, out: &mut Vec<u8>) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            return out.push(byte);
        }
        out.push(byte | 0x80);
    }
}

/// Appends one custom section: `res:PATH` for a file, `lib:NAME` for a library.
pub fn pack(cart: &mut Vec<u8>, name: &str, content: &[u8]) {
    let mut body = Vec::new();
    write_size(name.len(), &mut body);
    body.extend(name.as_bytes());
    body.extend(content);
    cart.push(0);
    write_size(body.len(), cart);
    cart.extend(body);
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

    #[test]
    fn compressed_files_come_back_and_damaged_ones_do_not() {
        let content = b"1111....".repeat(100);
        let packed = compress(&content);
        assert!(packed.len() < 60);
        let mut huge = packed.clone();
        huge[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        let mut wrong = packed.clone();
        wrong[4] ^= 1;
        let list = [("plain", b"abc".to_vec()), ("good", packed.clone()), ("cut", packed[..12].to_vec()), ("huge", huge), ("wrong", wrong), ("short", b"FZIP".to_vec())];
        let mut files: HashMap<String, Vec<u8>> = list.into_iter().map(|(n, c)| (n.to_owned(), c)).collect();
        expand(&mut files);
        assert_eq!((files.len(), &files["plain"][..], &files["good"], &files["short"][..]), (3, &b"abc"[..], &content, &b"FZIP"[..]));
    }
}
