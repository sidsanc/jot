// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

//! SHA-256 of a model file. The engine does not load or run the model.

use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::Path;

pub fn file_sha256(path: &Path) -> std::io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buf)?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
    }
    Ok(hex(&hasher.finalize()))
}

pub fn digest_matches(path: &Path, expected: &str) -> std::io::Result<bool> {
    let actual = file_sha256(path)?;
    Ok(actual.eq_ignore_ascii_case(expected.trim()))
}

fn hex(bytes: impl AsRef<[u8]>) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let bytes = bytes.as_ref();
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0xf) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_temp(name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }

    #[test]
    fn sha256_of_known_bytes() {
        let path = write_temp("jot-sha256-hello.txt", b"hello");
        let digest = file_sha256(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(
            digest,
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
    }

    #[test]
    fn digest_match_ignores_case_and_rejects_a_swap() {
        let path = write_temp("jot-sha256-swap.txt", b"hello");
        let digest = file_sha256(&path).unwrap();
        assert!(digest_matches(&path, &digest.to_uppercase()).unwrap());
        assert!(!digest_matches(&path, "ab").unwrap());
        let _ = std::fs::remove_file(&path);
    }
}
