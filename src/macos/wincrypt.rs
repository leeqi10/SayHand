//! M0 macOS stub for Windows DPAPI / BCrypt (`src/wincrypt.rs`).
//! To be replaced in M4 with macOS Keychain / Security.framework (and CSPRNG / SHA-256 / RS256).
use anyhow::{Result, bail};

pub fn random<const N: usize>() -> [u8; N] {
    unimplemented!("macOS CSPRNG not implemented yet (planned for M4)")
}

pub fn sha256(_data: &[u8]) -> [u8; 32] {
    unimplemented!("macOS SHA-256 not implemented yet (planned for M4)")
}

pub fn rs256(_modulus: &[u8], _exponent: &[u8], _data: &[u8], _sig: &[u8]) -> bool {
    false
}

pub fn seal(_plain: &[u8]) -> Result<Vec<u8>> {
    bail!("macOS Keychain 加密尚未实现（计划于 M4）")
}

pub fn unseal(_sealed: &[u8]) -> Result<Vec<u8>> {
    bail!("macOS Keychain 解密尚未实现（计划于 M4）")
}
