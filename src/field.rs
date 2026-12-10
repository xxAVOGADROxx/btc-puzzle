//! El cuerpo finito F_p con p = 2^256 - 2^32 - 977, el primo de secp256k1.
//!
//! Un elemento es un entero 0 <= a < p guardado en 4 "limbs" de 64 bits
//! (little-endian: limbs[0] son los 64 bits menos significativos).
//! Ver journal/02-aritmetica-modular.md.

use std::ops::{Add, Mul, Neg, Sub};

/// 2^256 ≡ C (mod p), porque p = 2^256 - C.  Este es el truco que hace rápido a secp256k1.
pub const C: u64 = 0x1_0000_03D1; // 2^32 + 977

/// p en limbs.
pub const P: [u64; 4] = [0xFFFF_FFFE_FFFF_FC2F, u64::MAX, u64::MAX, u64::MAX];
/// p - 2, el exponente del inverso de Fermat: a^(p-2) = a^(-1).
const P_MINUS_2: [u64; 4] = [0xFFFF_FFFE_FFFF_FC2D, u64::MAX, u64::MAX, u64::MAX];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub struct Fe(pub [u64; 4]);

#[inline(always)]
fn geq_p(a: &[u64; 4]) -> bool {
    for i in (0..4).rev() {
        if a[i] != P[i] {
            return a[i] > P[i];
        }
    }
    true
}

#[inline(always)]
fn sub_p(a: &mut [u64; 4]) {
    let mut borrow = 0u64;
    for i in 0..4 {
        let (d1, b1) = a[i].overflowing_sub(P[i]);
        let (d2, b2) = d1.overflowing_sub(borrow);
        a[i] = d2;
        borrow = (b1 | b2) as u64;
    }
}

/// Suma C a un número de 256 bits, módulo 2^256.
#[inline(always)]
fn add_c(a: &mut [u64; 4]) {
    let mut carry = C as u128;
    for limb in a.iter_mut() {
        let v = *limb as u128 + carry;
        *limb = v as u64;
        carry = v >> 64;
    }
}

impl Fe {
    pub const ZERO: Fe = Fe([0; 4]);
    pub const ONE: Fe = Fe([1, 0, 0, 0]);

    pub fn from_u64(v: u64) -> Fe {
        Fe([v, 0, 0, 0])
    }

    /// Bytes big-endian (como se escriben en Bitcoin) -> elemento, reduciendo si hace falta.
    pub fn from_be_bytes(b: &[u8; 32]) -> Fe {
        let mut l = [0u64; 4];
        for i in 0..4 {
            l[3 - i] = u64::from_be_bytes(b[8 * i..8 * i + 8].try_into().unwrap());
        }
        if geq_p(&l) {
            sub_p(&mut l);
        }
        Fe(l)
    }

    pub fn to_be_bytes(&self) -> [u8; 32] {
        let mut b = [0u8; 32];
        for i in 0..4 {
            b[8 * i..8 * i + 8].copy_from_slice(&self.0[3 - i].to_be_bytes());
        }
        b
    }

    /// "79BE66..." (hasta 64 dígitos hex) -> elemento.
    pub fn from_hex(s: &str) -> Fe {
        let s = format!("{:0>64}", s);
        let mut b = [0u8; 32];
        for i in 0..32 {
            b[i] = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).expect("hex inválido");
        }
        Fe::from_be_bytes(&b)
    }

    pub fn to_hex(&self) -> String {
        self.to_be_bytes().iter().map(|b| format!("{b:02x}")).collect()
    }

    pub fn is_zero(&self) -> bool {
        self.0 == [0; 4]
    }

    pub fn is_odd(&self) -> bool {
        self.0[0] & 1 == 1
    }

    #[inline(always)]
    pub fn square(self) -> Fe {
        self * self
    }

    /// a^e por "elevar al cuadrado y multiplicar" (igual que en RSA).
    pub fn pow(self, e: &[u64; 4]) -> Fe {
        let mut r = Fe::ONE;
        for i in (0..4).rev() {
            for bit in (0..64).rev() {
                r = r.square();
                if (e[i] >> bit) & 1 == 1 {
                    r = r * self;
                }
            }
        }
        r
    }

    /// Inverso multiplicativo por el pequeño teorema de Fermat: a^(p-1) = 1  =>  a^(p-2) = a^(-1).
    /// Cuesta ~256 cuadrados + ~250 productos: es la operación cara (de ahí el truco de Montgomery).
    pub fn inv(self) -> Fe {
        debug_assert!(!self.is_zero(), "0 no tiene inverso");
        self.pow(&P_MINUS_2)
    }
}

impl Add for Fe {
    type Output = Fe;
    #[inline(always)]
    fn add(self, rhs: Fe) -> Fe {
        let (a, b) = (self.0, rhs.0);
        let mut r = [0u64; 4];
        let mut carry = 0u128;
        for i in 0..4 {
            let v = a[i] as u128 + b[i] as u128 + carry;
            r[i] = v as u64;
            carry = v >> 64;
        }
        if carry != 0 {
            add_c(&mut r); // r + 2^256 ≡ r + C
        }
        if geq_p(&r) {
            sub_p(&mut r);
        }
        Fe(r)
    }
}

impl Sub for Fe {
    type Output = Fe;
    #[inline(always)]
    fn sub(self, rhs: Fe) -> Fe {
        let (a, b) = (self.0, rhs.0);
        let mut r = [0u64; 4];
        let mut borrow = 0u64;
        for i in 0..4 {
            let (d1, b1) = a[i].overflowing_sub(b[i]);
            let (d2, b2) = d1.overflowing_sub(borrow);
            r[i] = d2;
            borrow = (b1 | b2) as u64;
        }
        if borrow != 0 {
            // r = a - b + 2^256; queremos a - b + p = r - C
            let mut borrow = 0u64;
            let c = [C, 0, 0, 0];
            for i in 0..4 {
                let (d1, b1) = r[i].overflowing_sub(c[i]);
                let (d2, b2) = d1.overflowing_sub(borrow);
                r[i] = d2;
                borrow = (b1 | b2) as u64;
            }
        }
        Fe(r)
    }
}

impl Neg for Fe {
    type Output = Fe;
    fn neg(self) -> Fe {
        Fe::ZERO - self
    }
}

impl Mul for Fe {
    type Output = Fe;
    /// Producto de escuela (4x4 limbs -> 8 limbs) y luego reducción usando 2^256 ≡ C.
    #[inline(always)]
    fn mul(self, rhs: Fe) -> Fe {
        let (a, b) = (self.0, rhs.0);
        let mut t = [0u64; 8];
        for i in 0..4 {
            let mut carry = 0u128;
            for j in 0..4 {
                let v = t[i + j] as u128 + (a[i] as u128) * (b[j] as u128) + carry;
                t[i + j] = v as u64;
                carry = v >> 64;
            }
            t[i + 4] = carry as u64;
        }
        // t = H·2^256 + L  ≡  H·C + L   (H·C cabe en ~289 bits: 5 limbs)
        let mut r = [0u64; 4];
        let mut carry = 0u128;
        for i in 0..4 {
            let v = t[i] as u128 + (t[i + 4] as u128) * (C as u128) + carry;
            r[i] = v as u64;
            carry = v >> 64;
        }
        // lo que sobra (carry, < 2^34) vale carry·2^256 ≡ carry·C
        let mut c2 = carry * C as u128;
        for limb in r.iter_mut() {
            let v = *limb as u128 + c2;
            *limb = v as u64;
            c2 = v >> 64;
        }
        if c2 != 0 {
            add_c(&mut r);
        }
        if geq_p(&r) {
            sub_p(&mut r);
        }
        Fe(r)
    }
}
