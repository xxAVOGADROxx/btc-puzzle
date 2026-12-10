//! cargo run --release --example 01_entropia
//!
//! Cuántas claves hay en el puzzle #n y cuánto se tarda en promedio (la mitad del rango)
//! con distintas máquinas.  Las velocidades de CPU las medimos en este PC
//! (`loteria --bench`); la de GPU es una estimación de herramientas públicas.

fn human_time(s: f64) -> String {
    let year = 3.156e7;
    if s >= 1e4 * year {
        return format!("{:.1e} años", s / year);
    }
    let units = [(year, "años"), (86400.0, "días"), (3600.0, "h"), (60.0, "min"), (1.0, "s"), (1e-3, "ms"), (1e-6, "µs")];
    for (u, name) in units {
        if s >= u {
            return format!("{:.1} {}", s / u, name);
        }
    }
    format!("{:.0} ns", s * 1e9)
}

fn main() {
    let machines = [
        ("Python (1 hilo)", 8.2e4),
        ("Rust (1 hilo)", 4.2e6),
        ("Rust (24 hilos)", 7.2e7),
        ("GPU RTX 4090 ~", 5.0e9),
    ];
    print!("| n  | bits de entropía | claves en el rango |");
    for (m, _) in machines {
        print!(" {m} |");
    }
    println!();
    println!("|---:|---:|---:|{}", "---:|".repeat(machines.len()));
    for n in [8u32, 14, 20, 30, 40, 50, 60, 66, 70, 71, 80, 100, 128, 160, 256] {
        let keys = 2f64.powi(n as i32 - 1);
        print!("| {n} | {} | {:.3e} |", n - 1, keys);
        for (_, rate) in machines {
            print!(" {} |", human_time(keys / 2.0 / rate));
        }
        println!();
    }
    println!("\nCada fila +1 bit = el doble de trabajo.  +10 bits = ×1024.");
    println!("Edad del universo ≈ 1.38e10 años.");
}
