//! cargo run --release --example 03_curva_juguete
//!
//! Capítulo 3, paso a paso: la MISMA ecuación de Bitcoin, y² = x³ + 7, pero en relojes
//! pequeños (13 y 43) para poder ver todos los puntos y hacer las sumas a mano.

type Pt = Option<(i64, i64)>; // None = el punto especial O

/// Meter un número en el reloj de p horas (resto, siempre positivo).
fn md(a: i64, p: i64) -> i64 {
    a.rem_euclid(p)
}

/// Compañero (inverso) de a en el reloj de p, con el atajo de Fermat: a^(p-2).
fn inv(a: i64, p: i64) -> i64 {
    let (mut r, mut b, mut e) = (1i64, md(a, p), p - 2);
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % p;
        }
        b = b * b % p;
        e >>= 1;
    }
    r
}

/// La receta de sumar puntos (sección 3.5).
fn add(p1: Pt, p2: Pt, p: i64) -> Pt {
    let ((x1, y1), (x2, y2)) = match (p1, p2) {
        (None, q) => return q, // O + Q = Q
        (q, None) => return q,
        (Some(a), Some(b)) => (a, b),
    };
    if x1 == x2 && md(y1 + y2, p) == 0 {
        return None; // un punto más su pareja = O
    }
    let m = if (x1, y1) == (x2, y2) {
        md(3 * x1 * x1 % p * inv(2 * y1, p), p) // doblar: 3x²/(2y)
    } else {
        md((y2 - y1) * inv(x2 - x1, p), p) // recta: (y2-y1)/(x2-x1)
    };
    let x3 = md(m * m - x1 - x2, p);
    Some((x3, md(m * (x1 - x3) - y1, p)))
}

/// La misma receta, imprimiendo cada paso como en las secciones 3.6 y 3.7.
fn add_verbose(a: (i64, i64), b: (i64, i64), p: i64) -> (i64, i64) {
    let ((x1, y1), (x2, y2)) = (a, b);
    let (num, den) = if a == b { (3 * x1 * x1, 2 * y1) } else { (y2 - y1, x2 - x1) };
    if a == b {
        println!("  Paso 1 (doblar): m = 3·{x1}² / (2·{y1}) = {num} / {den}");
    } else {
        println!("  Paso 1 (recta):  m = ({y2} - {y1}) / ({x2} - {x1}) = {num} / {den}");
    }
    let (n, d) = (md(num, p), md(den, p));
    let di = inv(d, p);
    println!("           en el reloj: {n} / {d};  compañero de {d} = {di}  ({d}·{di} = {} → 1)", d * di);
    let m = n * di % p;
    println!("           m = {n} · {di} = {} → {m}", n * di);
    let x3 = md(m * m - x1 - x2, p);
    println!("  Paso 2:  x₃ = {m}² - {x1} - {x2} = {} → {x3}", m * m - x1 - x2);
    let y3 = md(m * (x1 - x3) - y1, p);
    println!("  Paso 3:  y₃ = {m}·({x1} - {x3}) - {y1} = {} → {y3}", m * (x1 - x3) - y1);
    println!("  Resultado: ({x3}, {y3})");
    println!("  Comprobación: y² = {} → {}   x³+7 = {} → {}   {}",
        y3 * y3, md(y3 * y3, p), x3 * x3 * x3 + 7, md(x3 * x3 * x3 + 7, p),
        if md(y3 * y3 - x3 * x3 * x3 - 7, p) == 0 { "✓ está en la curva" } else { "✗" });
    (x3, y3)
}

fn points(p: i64) -> Vec<(i64, i64)> {
    let mut v = vec![];
    for x in 0..p {
        for y in 0..p {
            if md(y * y - (x * x * x + 7), p) == 0 {
                v.push((x, y));
            }
        }
    }
    v
}

fn main() {
    println!("== 3.1  ¿Está el punto en la curva?  (reloj de 43)\n");
    for (x, y) in [(2i64, 12i64), (2, 13)] {
        let (l, r) = (md(y * y, 43), md(x * x * x + 7, 43));
        println!("  ({x},{y}):  y² = {} → {l}    x³+7 = {} → {r}    {}", y * y, x * x * x + 7,
            if l == r { "sí está ✓" } else { "no está ✗" });
    }

    println!("\n== 3.2  Todos los puntos en el reloj de 13, a mano\n");
    let p = 13;
    print!("  y      |");
    (0..p).for_each(|y| print!("{y:>3}"));
    print!("\n  y²     |");
    (0..p).for_each(|y| print!("{:>3}", y * y % p));
    print!("\n\n  x      |");
    (0..p).for_each(|x| print!("{x:>3}"));
    print!("\n  x³ + 7 |");
    (0..p).for_each(|x| print!("{:>3}", md(x * x * x + 7, p)));
    println!("\n\n  Coincidencias (x³+7 que también es algún y²): {:?}", points(p));
    println!("  {} puntos + O = {} en total.", points(p).len(), points(p).len() + 1);

    let p = 43;
    let pts = points(p);
    println!("\n== 3.3  Todos los puntos en el reloj de {p}  (eje x →, eje y ↑)\n");
    for y in (0..p).rev() {
        print!("  {y:>3} ");
        for x in 0..p {
            print!("{}", if pts.contains(&(x, y)) { "●" } else { "·" });
        }
        println!();
    }
    println!("      x = 0 … {}", p - 1);
    println!("  {} puntos + O = {} en total.  Simetría: (x, y) y (x, {p} - y).", pts.len(), pts.len() + 1);

    let g = (2i64, 12i64);
    println!("\n== 3.6  Doblar: G + G con G = {g:?}\n");
    let g2 = add_verbose(g, g, p);
    println!("\n== 3.7  Sumar distintos: G + 2G\n");
    let g3 = add_verbose(g, g2, p);
    assert_eq!(Some(g3), add(Some(g), Some(g2), p));

    println!("\n== 3.8  k·G para todos los k  (clave privada k → clave pública kG)\n");
    let mut q: Pt = None;
    let mut table = vec![None];
    let order = pts.len() + 1;
    for k in 1..=order {
        q = add(q, Some(g), p);
        table.push(q);
        match q {
            Some((x, y)) => print!("  {k:>3}G=({x:>2},{y:>2})"),
            None => print!("  {k:>3}G=   O   "),
        }
        if k % 6 == 0 {
            println!();
        }
    }
    println!("\n");

    println!("== 3.9  Doblar y sumar: 13G = 8G + 4G + G  en 5 pasos (en vez de 12)\n");
    let d2 = add(Some(g), Some(g), p);
    let d4 = add(d2, d2, p);
    let d8 = add(d4, d4, p);
    let s12 = add(d8, d4, p);
    let s13 = add(s12, Some(g), p);
    for (name, v) in [("2G = G + G     (doblar)", d2), ("4G = 2G + 2G   (doblar)", d4), ("8G = 4G + 4G   (doblar)", d8),
                      ("12G = 8G + 4G  (sumar) ", s12), ("13G = 12G + G  (sumar) ", s13)] {
        println!("  {name}  → {:?}", v.unwrap());
    }
    println!("  Tabla: 13G = {:?}  {}", table[13].unwrap(), if table[13] == s13 { "✓" } else { "✗" });
    println!("\n  Hacia adelante (k → kG): fácil.  Hacia atrás (kG → k): hay que buscar en la tabla.");
}
