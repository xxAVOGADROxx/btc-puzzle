//! cargo run --release --example 04_escalado
//!
//! El experimento central: en la curva REAL secp256k1, escondemos una clave en
//! [2^(n-1), 2^n) y la buscamos de dos formas, para n cada vez más grande:
//!
//!   fuerza bruta (sólo conocemos la dirección)  ~ 2^(n-1) / 2 claves en promedio
//!   baby-step giant-step (conocemos la pubkey)  ~ 2 · √(2^(n-1)) sumas de puntos
//!
//! Un hilo, para que los números sean comparables.

use btc_puzzle::address::{compressed, hash160};
use btc_puzzle::field::Fe;
use btc_puzzle::point::{self, mul_g, neg, Point};
use btc_puzzle::random_u128;
use btc_puzzle::walk::Walker;
use std::collections::HashMap;
use std::time::Instant;

/// Fuerza bruta: recorre el rango comparando hash160 (como la lotería).  Devuelve (k, claves probadas).
fn brute(n: u32, target: [u8; 20]) -> (u128, u128) {
    let lo = 1u128 << (n - 1);
    let mut w = Walker::new(1024);
    let mut out = Vec::new();
    let mut base = mul_g(lo);
    if hash160(&compressed(&base.unwrap())) == target {
        return (lo, 1);
    }
    let mut k = lo;
    loop {
        w.next_block(base, &mut out);
        for p in &out {
            k += 1;
            if hash160(&compressed(&p.unwrap())) == target {
                return (k, k - lo + 1);
            }
        }
        base = *out.last().unwrap();
    }
}

fn key_of(x: &Fe) -> u64 {
    x.0[0] // 64 bits de x bastan como clave de la tabla (colisiones se verifican)
}

/// BSGS: k = lo + i·m + j.  Devuelve (k, sumas de puntos, entradas en memoria).
fn bsgs(n: u32, q: Point) -> (u128, u128, usize) {
    let lo = 1u128 << (n - 1);
    let width = lo;
    let m = (width as f64).sqrt().ceil() as u128;
    // pasos de bebé: j·G para j = 1..=m  (con el Walker: rápido)
    let mut baby: HashMap<u64, u128> = HashMap::with_capacity(m as usize);
    let mut w = Walker::new(1024);
    let mut out = Vec::new();
    let mut base: Point = None;
    let mut j = 0u128;
    while j < m {
        w.next_block(base, &mut out);
        for p in &out {
            j += 1;
            baby.insert(key_of(&p.unwrap().x), j);
        }
        base = *out.last().unwrap();
    }
    // pasos de gigante: R_i = Q - lo·G - i·m·G
    let step = neg(mul_g(m));
    let mut r = point::add(q, neg(mul_g(lo)));
    let mut ops = j;
    for i in 0..=m {
        ops += 1;
        match r {
            None => return (lo + i * m, ops, baby.len()),
            Some(a) => {
                if let Some(&j) = baby.get(&key_of(&a.x)) {
                    for k in [lo + i * m + j, (lo + i * m).wrapping_sub(j)] {
                        if mul_g(k) == q {
                            return (k, ops, baby.len());
                        }
                    }
                }
            }
        }
        r = point::add(r, step);
    }
    panic!("no encontrada");
}

fn main() {
    println!("## Fuerza bruta (sólo la dirección)\n");
    println!("| n | claves en el rango | probadas | tiempo | claves/s |");
    println!("|---:|---:|---:|---:|---:|");
    let mut brute_rate = 0.0;
    for n in (16..=32).step_by(2) {
        let k = (1u128 << (n - 1)) + random_u128() % (1u128 << (n - 1));
        let target = hash160(&compressed(&mul_g(k).unwrap()));
        let t = Instant::now();
        let (found, tried) = brute(n, target);
        let dt = t.elapsed().as_secs_f64();
        assert_eq!(found, k);
        brute_rate = tried as f64 / dt;
        println!("| {n} | {:.2e} | {:.2e} | {:.3} s | {:.2e} |", 2f64.powi(n as i32 - 1), tried as f64, dt, brute_rate);
    }

    println!("\n## Baby-step giant-step (la clave pública es conocida)\n");
    println!("| n | claves en el rango | sumas de puntos | tabla (entradas) | tiempo |");
    println!("|---:|---:|---:|---:|---:|");
    let mut bsgs_rate = 0.0;
    for n in (16..=44).step_by(4) {
        let k = (1u128 << (n - 1)) + random_u128() % (1u128 << (n - 1));
        let q = mul_g(k);
        let t = Instant::now();
        let (found, ops, mem) = bsgs(n, q);
        let dt = t.elapsed().as_secs_f64();
        assert_eq!(found, k);
        bsgs_rate = ops as f64 / dt;
        println!("| {n} | {:.2e} | {:.2e} | {:.2e} | {:.3} s |", 2f64.powi(n as i32 - 1), ops as f64, mem as f64, dt);
    }

    println!("\n## Extrapolación a puzzles reales (1 hilo de este PC)\n");
    println!("| puzzle | fuerza bruta (promedio) | BSGS/Kangaroo (si la pubkey se conociera) |");
    println!("|---:|---:|---:|");
    for n in [66u32, 71, 135, 160, 256] {
        let w = 2f64.powi(n as i32 - 1);
        let yb = w / 2.0 / brute_rate / 3.156e7;
        let ys = 2.0 * w.sqrt() / bsgs_rate / 3.156e7;
        println!("| #{n} | {yb:.2e} años | {ys:.2e} años |");
    }
}
