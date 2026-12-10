//! cargo run --release --example 02_modular
//!
//! Capítulo 2, paso a paso: el reloj, los compañeros (inversos), dividir, por qué primo,
//! el atajo de Fermat y (para curiosos) Euclides y el truco del primo de Bitcoin.
//! Cambia P para probar con otro reloj.

const P: u64 = 17;

fn md(a: i64, p: u64) -> u64 {
    a.rem_euclid(p as i64) as u64
}

/// Busca el compañero de a probando x = 1, 2, 3, … e imprime cada intento.
fn companero_probando(a: u64, p: u64) -> Option<u64> {
    println!("    {:>3} {:>6} {:>8}", "x", "a·x", "en reloj");
    for x in 1..p {
        let r = a * x % p;
        println!("    {:>3} {:>6} {:>8}{}", x, a * x, r, if r == 1 { "   ✓" } else { "" });
        if r == 1 {
            return Some(x);
        }
    }
    None
}

fn main() {
    let p = P;
    println!("== 2.1  El reloj de {p} horas: dar vueltas = quedarse con el resto\n");
    for n in [19u64, 35, 70, 100, 17] {
        let q = n / p;
        let veces = if q == 1 { "vez" } else { "veces" };
        println!("  {n:>3}: cabe {q} {veces} ({}), sobra {n} - {} = {}", q * p, q * p, n % p);
    }

    println!("\n== 2.2  Sumar, restar, multiplicar\n");
    println!("  5 + 14 = 19  →  {}", md(5 + 14, p));
    println!("  3 - 9  = -6  →  {}   (si sale negativo, súmale {p})", md(3 - 9, p));
    println!("  5 · 14 = 70  →  {}", md(5 * 14, p));

    println!("\n== 2.3  El compañero de 5: probar x = 1, 2, 3, … hasta que 5·x caiga en 1\n");
    let c5 = companero_probando(5, p).unwrap();
    println!("\n  ⇒ el compañero de 5 es {c5}\n");
    println!("  Tabla completa (se lee por columnas):");
    print!("  a    |");
    for a in 1..p {
        print!("{a:>3}");
    }
    print!("\n  a⁻¹  |");
    let inv: Vec<u64> = (1..p).map(|a| (1..p).find(|x| a * x % p == 1).unwrap()).collect();
    for c in &inv {
        print!("{c:>3}");
    }
    println!("\n");
    println!("  Dividir = multiplicar por el compañero:");
    let i5 = inv[4];
    println!("    3 / 5 = 3 · {i5} = {} → {}     comprobación: {} · 5 = {} → {}", 3 * i5, 3 * i5 % p, 3 * i5 % p, 3 * i5 % p * 5, 3 * i5 % p * 5 % p);
    let i3 = inv[2];
    println!("    10 / 3 = 10 · {i3} = {} → {}   comprobación: {} · 3 = {} → {}", 10 * i3, 10 * i3 % p, 10 * i3 % p, 10 * i3 % p * 3, 10 * i3 % p * 3 % p);

    println!("\n== 2.4  ¿Por qué primo?  En el reloj de 15 (= 3·5):\n");
    for a in [5u64, 3, 7] {
        print!("  {a}·x |");
        for x in 1..15 {
            print!("{:>3}", a * x % 15);
        }
        let has = (1..15).find(|x| a * x % 15 == 1);
        println!("   → {}", has.map(|x| format!("compañero {x}")).unwrap_or("nunca sale 1: sin compañero".into()));
    }

    println!("\n== 2.5  Atajo de Fermat: el compañero de a es a^(p-2)   (p - 2 = {})\n", p - 2);
    let (a, e) = (5u64, p - 2);
    let mut sq = a;
    let mut acc = 1u64;
    let mut used = vec![];
    for bit in 0..64 {
        if e >> bit == 0 {
            break;
        }
        let pot = 1u64 << bit;
        println!("  {a}^{pot:<2} = {sq:>3}{}", if e >> bit & 1 == 1 { "   ← se usa" } else { "" });
        if e >> bit & 1 == 1 {
            acc = acc * sq % p;
            used.push(pot);
        }
        sq = sq * sq % p;
    }
    println!("  {e} = {}  ⇒  {a}^{e} → {acc}   (igual que probando: {c5})", used.iter().rev().map(|u| u.to_string()).collect::<Vec<_>>().join(" + "));

    println!("\n== 2.8  Para curiosos: Euclides extendido para 5⁻¹ mod {p}\n");
    let (mut r0, mut r1, mut s0, mut s1) = (5i64, p as i64, 1i64, 0i64);
    println!("    {:>4} {:>4} {:>5}", "q", "r", "s");
    while r1 != 0 {
        let q = r0 / r1;
        (r0, r1) = (r1, r0 - q * r1);
        (s0, s1) = (s1, s0 - q * s1);
        println!("    {:>4} {:>4} {:>5}", q, r0, s0);
    }
    println!("    ⇒ {s0}·5 ≡ 1  ⇒  5⁻¹ = {}", s0.rem_euclid(p as i64));

    println!("\n== 2.8  Para curiosos: el truco 2^256 ≡ C, en miniatura (p = 2^8 - 5 = 251)\n");
    let (pm, c, x, y) = (251u64, 5u64, 200u64, 177u64);
    let t = x * y;
    let (h, l) = (t >> 8, t & 0xff);
    let r1 = h * c + l;
    let (h2, l2) = (r1 >> 8, r1 & 0xff);
    let r2 = h2 * c + l2;
    println!("  {x}·{y} = {t} = {h}·256 + {l}  ≡ {h}·{c} + {l} = {r1}");
    println!("        = {h2}·256 + {l2}  ≡ {h2}·{c} + {l2} = {r2}  ≡ {}   (directo: {t} mod {pm} = {})", r2 % pm, t % pm);
}
