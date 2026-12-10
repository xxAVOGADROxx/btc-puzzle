//! De clave pública a dirección Bitcoin "1...".  Ver journal/05-de-clave-a-direccion.md.
//!
//!   K = (x, y)  ->  02|03 ‖ x  (33 bytes)  ->  SHA-256  ->  RIPEMD-160  ->  Base58Check

use crate::point::Affine;
use ripemd::Ripemd160;
use sha2::{Digest, Sha256};

/// Clave pública comprimida: el prefijo dice si y es par (02) o impar (03); x va entero.
#[inline(always)]
pub fn compressed(p: &Affine) -> [u8; 33] {
    let mut out = [0u8; 33];
    out[0] = if p.y.is_odd() { 0x03 } else { 0x02 };
    out[1..].copy_from_slice(&p.x.to_be_bytes());
    out
}

#[inline(always)]
pub fn hash160(data: &[u8]) -> [u8; 20] {
    Ripemd160::digest(Sha256::digest(data)).into()
}

const B58: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

fn double_sha(data: &[u8]) -> [u8; 32] {
    Sha256::digest(Sha256::digest(data)).into()
}

/// Base58Check: payload ‖ primeros 4 bytes de SHA256(SHA256(payload)), escrito en base 58.
pub fn base58check(payload: &[u8]) -> String {
    let mut raw = payload.to_vec();
    raw.extend_from_slice(&double_sha(payload)[..4]);
    // división larga en base 58 sobre el número big-endian `raw`
    let mut digits: Vec<u8> = Vec::new();
    let mut num = raw.clone();
    while num.iter().any(|&b| b != 0) {
        let mut rem = 0u32;
        for b in num.iter_mut() {
            let acc = (rem << 8) | *b as u32;
            *b = (acc / 58) as u8;
            rem = acc % 58;
        }
        digits.push(B58[rem as usize]);
    }
    let zeros = raw.iter().take_while(|&&b| b == 0).count();
    let mut s = "1".repeat(zeros);
    s.extend(digits.iter().rev().map(|&c| c as char));
    s
}

pub fn address_from_h160(h: &[u8; 20]) -> String {
    let mut payload = vec![0x00]; // versión 0 = dirección P2PKH de mainnet
    payload.extend_from_slice(h);
    base58check(&payload)
}

pub fn address(p: &Affine) -> String {
    address_from_h160(&hash160(&compressed(p)))
}

/// Dirección "1..." -> los 20 bytes del hash160, comprobando el checksum.
pub fn h160_from_address(s: &str) -> Result<[u8; 20], String> {
    let mut num = vec![0u8; 25];
    for c in s.bytes() {
        let d = B58.iter().position(|&x| x == c).ok_or(format!("carácter inválido {:?}", c as char))?;
        let mut carry = d as u32;
        for b in num.iter_mut().rev() {
            let acc = (*b as u32) * 58 + carry;
            *b = acc as u8;
            carry = acc >> 8;
        }
        if carry != 0 {
            return Err("dirección demasiado larga".into());
        }
    }
    if num[0] != 0x00 {
        return Err("no es una dirección P2PKH (versión 0)".into());
    }
    if double_sha(&num[..21])[..4] != num[21..] {
        return Err("checksum incorrecto".into());
    }
    Ok(num[1..21].try_into().unwrap())
}
