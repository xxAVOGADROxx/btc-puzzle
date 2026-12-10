//! cargo run --release --example 06_coste_por_clave
//!
//! ¿En qué se va el tiempo de cada clave probada?  Y el truco de Montgomery con números pequeños.

use btc_puzzle::address::{compressed, hash160};
use btc_puzzle::field::Fe;
use btc_puzzle::point::{self, mul_g};
use btc_puzzle::random_u128;
use btc_puzzle::walk::Walker;
use ripemd::Ripemd160;
use sha2::{Digest, Sha256};
use std::hint::black_box;
use std::time::Instant;

fn ns<F: FnMut()>(iters: u32, mut f: F) -> f64 {
    let t = Instant::now();
    for _ in 0..iters {
        f();
    }
    t.elapsed().as_nanos() as f64 / iters as f64
}

fn main() {
    println!("== 1. Truco de Montgomery en F_17: invertir 3, 5, 6 con UNA sola inversión\n");
    let p = 17u64;
    let inv = |a: u64| (1..p).find(|x| a * x % p == 1).unwrap();
    let (a, b, c) = (3u64, 5, 6);
    let (ab, abc) = (a * b % p, a * b % p * c % p);
    println!("  prefijos: a = {a},  ab = {ab},  abc = {abc}");
    let i_abc = inv(abc);
    println!("  la única inversión: (abc)⁻¹ = {abc}⁻¹ = {i_abc}");
    let ic = i_abc * ab % p;
    let i_ab = i_abc * c % p;
    let ib = i_ab * a % p;
    let ia = i_ab * b % p;
    println!("  c⁻¹ = (abc)⁻¹·ab = {ic}    (ab)⁻¹ = (abc)⁻¹·c = {i_ab}");
    println!("  b⁻¹ = (ab)⁻¹·a  = {ib}    a⁻¹ = (ab)⁻¹·b  = {ia}");
    println!("  comprobación: {a}·{ia} = {}, {b}·{ib} = {}, {c}·{ic} = {}  (mod 17)", a * ia % p, b * ib % p, c * ic % p);

    println!("\n== 2. Precio de cada operación en este CPU (1 hilo)\n");
    let x = Fe::from_hex(&format!("{:032x}{:032x}", random_u128(), random_u128()));
    let y = Fe::from_hex(&format!("{:032x}{:032x}", random_u128(), random_u128()));
    let t_mul = ns(5_000_000, || { black_box(black_box(x) * black_box(y)); });
    let t_inv = ns(20_000, || { black_box(black_box(x).inv()); });
    let g = mul_g(random_u128());
    let t_add = ns(20_000, || { black_box(point::add(black_box(g), black_box(g))); });
    let t_kg = ns(200, || { black_box(mul_g(black_box(random_u128()))); });
    let pk = compressed(&g.unwrap());
    let t_sha = ns(2_000_000, || { black_box(Sha256::digest(black_box(&pk))); });
    let d = Sha256::digest(pk);
    let t_rip = ns(2_000_000, || { black_box(Ripemd160::digest(black_box(&d))); });
    let mut w = Walker::new(1024);
    let mut out = Vec::new();
    let t_walk = ns(2_000, || { w.next_block(black_box(g), &mut out); }) / 1024.0;
    let t_key = ns(1_000, || {
        w.next_block(black_box(g), &mut out);
        for p in &out {
            black_box(hash160(&compressed(&p.unwrap())));
        }
    }) / 1024.0;
    println!("| operación | ns | en multiplicaciones |");
    println!("|---|---:|---:|");
    for (name, t) in [
        ("multiplicación en F_p", t_mul),
        ("inversión en F_p (Fermat)", t_inv),
        ("suma de puntos (con inversión)", t_add),
        ("k·G completo (k de 128 bits)", t_kg),
        ("siguiente punto con el Walker (lotes de 1024)", t_walk),
        ("SHA-256 de 33 bytes (SHA-NI)", t_sha),
        ("RIPEMD-160 de 32 bytes", t_rip),
        ("**una clave completa** (punto + hash160)", t_key),
    ] {
        println!("| {name} | {t:.1} | {:.1} |", t / t_mul);
    }
    println!("\n  ⇒ {:.2} M claves/s por hilo.  El hash pesa ≈ {:.0}% del total.", 1e3 / t_key, 100.0 * (t_sha + t_rip) / t_key);
}
