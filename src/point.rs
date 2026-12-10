//! La curva secp256k1:  y^2 = x^3 + 7  sobre F_p.  Ver journal/03-curvas-elipticas.md.

use crate::field::Fe;

/// Un punto "normal" de la curva, en coordenadas afines (x, y).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Affine {
    pub x: Fe,
    pub y: Fe,
}

/// Un punto del grupo: o un punto afín, o el punto en el infinito O (None), que hace de "cero".
pub type Point = Option<Affine>;

/// Escalares (claves privadas) en 4 limbs little-endian.
pub type Scalar = [u64; 4];

/// El generador G que fija el estándar.
pub fn g() -> Affine {
    Affine {
        x: Fe::from_hex("79BE667EF9DCBBAC55A06295CE870B07029BFCDB2DCE28D959F2815B16F81798"),
        y: Fe::from_hex("483ADA7726A3C4655DA4FBFC0E1108A8FD17B448A68554199C47D08FFB10D4B8"),
    }
}

impl Affine {
    pub fn is_on_curve(&self) -> bool {
        self.y.square() == self.x.square() * self.x + Fe::from_u64(7)
    }
    pub fn neg(&self) -> Affine {
        Affine { x: self.x, y: -self.y }
    }
}

/// P + Q con la regla de la cuerda y la tangente.
pub fn add(p: Point, q: Point) -> Point {
    let (p, q) = match (p, q) {
        (None, q) => return q,
        (p, None) => return p,
        (Some(p), Some(q)) => (p, q),
    };
    let m = if p.x == q.x {
        if (p.y + q.y).is_zero() {
            return None; // P + (-P) = O
        }
        // tangente: m = 3x^2 / 2y
        let x2 = p.x.square();
        (x2 + x2 + x2) * (p.y + p.y).inv()
    } else {
        // secante: m = (y2 - y1) / (x2 - x1)
        (q.y - p.y) * (q.x - p.x).inv()
    };
    let x3 = m.square() - p.x - q.x;
    let y3 = m * (p.x - x3) - p.y;
    Some(Affine { x: x3, y: y3 })
}

pub fn neg(p: Point) -> Point {
    p.map(|a| a.neg())
}

/// k·P por "doblar y sumar": O(log k) operaciones aunque k sea enorme.
pub fn mul(k: &Scalar, p: Point) -> Point {
    let mut r: Point = None;
    let mut base = p;
    for limb in k {
        for bit in 0..64 {
            if (limb >> bit) & 1 == 1 {
                r = add(r, base);
            }
            base = add(base, base);
        }
    }
    r
}

pub fn scalar_from_u128(k: u128) -> Scalar {
    [k as u64, (k >> 64) as u64, 0, 0]
}

/// k·G para k < 2^128 (suficiente para cualquier puzzle <= #128).
pub fn mul_g(k: u128) -> Point {
    mul(&scalar_from_u128(k), Some(g()))
}
