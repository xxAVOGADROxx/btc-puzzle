//! secp256k1 y direcciones Bitcoin escritas desde cero, para aprender y para la lotería.
//!
//! - [`field`]   aritmética en F_p                (journal/02)
//! - [`point`]   la curva y la suma de puntos     (journal/03)
//! - [`address`] clave pública -> dirección "1…"  (journal/05)
//! - [`walk`]    recorrer claves consecutivas rápido (journal/06)

pub mod address;
pub mod field;
pub mod point;
pub mod walk;

/// Bytes aleatorios del sistema operativo (sin dependencias).
pub fn random_u128() -> u128 {
    use std::io::Read;
    let mut b = [0u8; 16];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut b))
        .expect("no pude leer /dev/urandom");
    u128::from_le_bytes(b)
}
