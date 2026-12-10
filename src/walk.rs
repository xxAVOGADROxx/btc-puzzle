//! Recorrer s·G, (s+1)·G, (s+2)·G, ... muy rápido.  Ver journal/06-la-loteria.md.
//!
//! Idea: precalculamos una tabla T[i] = (i+1)·G, i = 0..M.  Dado Q = s·G, los M puntos
//! Q + T[i] = (s+1+i)·G son *independientes* entre sí, así que sus M inversos
//! 1/(T[i].x - Q.x) se pueden calcular con UNA sola inversión (truco de Montgomery).
//! Coste por clave: ~6 multiplicaciones en vez de ~500.

use crate::field::Fe;
use crate::point::{self, Affine, Point};

pub struct Walker {
    table: Vec<Affine>, // T[i] = (i+1)·G
    dx: Vec<Fe>,
    prefix: Vec<Fe>,
}

/// Inversión por lotes (Montgomery): dados a_0..a_{n-1}, sustituye cada a_i por 1/a_i
/// usando 1 inversión y 3(n-1) multiplicaciones.  `prefix` es memoria de trabajo.
pub fn batch_invert(a: &mut [Fe], prefix: &mut Vec<Fe>) {
    let n = a.len();
    if n == 0 {
        return;
    }
    prefix.clear();
    let mut acc = Fe::ONE;
    for x in a.iter() {
        acc = acc * *x;
        prefix.push(acc); // prefix[i] = a_0·a_1·…·a_i
    }
    let mut inv = acc.inv(); // 1/(a_0·…·a_{n-1})
    for i in (1..n).rev() {
        let ai = a[i];
        a[i] = inv * prefix[i - 1]; // 1/a_i = (1/(a_0…a_i)) · (a_0…a_{i-1})
        inv = inv * ai; //              1/(a_0…a_{i-1})
    }
    a[0] = inv;
}

impl Walker {
    pub fn new(m: usize) -> Walker {
        let mut table = Vec::with_capacity(m);
        let g = point::g();
        let mut p = g;
        for _ in 0..m {
            table.push(p);
            p = point::add(Some(p), Some(g)).expect("i·G no es O para i pequeño");
        }
        Walker { table, dx: vec![Fe::ZERO; m], prefix: Vec::with_capacity(m) }
    }

    pub fn block_size(&self) -> usize {
        self.table.len()
    }

    /// Dado `base` = s·G, escribe en `out[i]` el punto (s+1+i)·G para i = 0..M.
    pub fn next_block(&mut self, base: Point, out: &mut Vec<Point>) {
        let m = self.table.len();
        out.clear();
        let q = match base {
            None => {
                out.extend(self.table.iter().map(|&t| Some(t)));
                return;
            }
            Some(q) => q,
        };
        // 1. denominadores x_T - x_Q  (si alguno es 0 —sólo pasa con s diminuto— lo apartamos)
        let mut special = false;
        for i in 0..m {
            let d = self.table[i].x - q.x;
            if d.is_zero() {
                special = true;
                self.dx[i] = Fe::ONE;
            } else {
                self.dx[i] = d;
            }
        }
        // 2. todos los inversos con una sola inversión
        batch_invert(&mut self.dx, &mut self.prefix);
        // 3. la suma afín con el inverso ya hecho
        for i in 0..m {
            let t = self.table[i];
            if special && t.x == q.x {
                out.push(point::add(Some(q), Some(t))); // camino lento: doblar o dar O
                continue;
            }
            let lambda = (t.y - q.y) * self.dx[i];
            let x3 = lambda.square() - q.x - t.x;
            let y3 = lambda * (q.x - x3) - q.y;
            out.push(Some(Affine { x: x3, y: y3 }));
        }
    }
}
