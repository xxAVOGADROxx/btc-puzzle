//! cargo run --release --example 05_direccion [clave_hex]
//!
//! Todos los pasos de clave privada -> dirección, con los bytes intermedios.
//! Por defecto usa la clave del puzzle #14 (0x2930).

use btc_puzzle::address::{address_from_h160, compressed};
use btc_puzzle::point::mul_g;
use ripemd::Ripemd160;
use sha2::{Digest, Sha256};

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn main() {
    let k = std::env::args().nth(1).map(|s| u128::from_str_radix(s.trim_start_matches("0x"), 16).unwrap()).unwrap_or(0x2930);
    println!("1. clave privada k        = {k:#x}  ({k} en decimal, {} bits)", 128 - k.leading_zeros());
    let p = mul_g(k).unwrap();
    println!("2. clave pública K = k·G");
    println!("     x = {}", p.x.to_hex());
    println!("     y = {}   (y es {})", p.y.to_hex(), if p.y.is_odd() { "impar" } else { "par" });
    let c = compressed(&p);
    println!("3. comprimida (02 si y par, 03 si impar, luego x):\n     {}", hex(&c));
    let s = Sha256::digest(c);
    println!("4. SHA-256                = {}", hex(&s));
    let r: [u8; 20] = Ripemd160::digest(s).into();
    println!("5. RIPEMD-160 (hash160)   = {}", hex(&r));
    let mut payload = vec![0u8];
    payload.extend_from_slice(&r);
    println!("6. versión 00 + hash160   = {}", hex(&payload));
    let chk = Sha256::digest(Sha256::digest(&payload));
    println!("7. checksum = SHA256(SHA256(·))[..4] = {}", hex(&chk[..4]));
    println!("8. Base58 de (6 ‖ 7)      = {}", address_from_h160(&r));
    println!("\nLo que el puzzle publica es SÓLO el paso 8.  Del 8 se vuelve al 5 (Base58 es reversible),");
    println!("pero del 5 al 3 no se puede volver: los hashes son de un solo sentido.");
}
