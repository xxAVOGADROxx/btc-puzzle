//! cargo run --release --example 07_paralelismo
//!
//! Capítulo 7: cómo varios hilos trabajan a la vez. Contamos cuántos números de un rango
//! son "interesantes" (aquí: múltiplos de 7), primero con 1 hilo y luego con N, para ver
//! el reparto del trabajo, el contador compartido (atómico) y la bandera de parada.
//! Es el mismo esqueleto que src/bin/loteria.rs, pero con una tarea de juguete.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::Arc;
use std::time::Instant;

const TOTAL: u64 = 2_000_000_000; // cuántos números revisar en total

/// Trabajo de un solo hilo: revisa [desde, hasta) y suma al contador compartido.
/// `paso` imita el coste de "una clave": un cálculo que no se puede saltar.
fn trabaja(desde: u64, hasta: u64, encontrados: &AtomicU64, parar: &AtomicBool) {
    let mut locales = 0u64;
    for n in desde..hasta {
        if parar.load(Relaxed) {
            break; // otro hilo pidió parar
        }
        if n % 7 == 0 {
            locales += 1;
        }
    }
    // Un solo toque al contador compartido al final: no en cada vuelta (ver cap. 7.4).
    encontrados.fetch_add(locales, Relaxed);
}

fn corre(hilos: usize) -> (u64, f64) {
    let encontrados = Arc::new(AtomicU64::new(0));
    let parar = Arc::new(AtomicBool::new(false));
    let t0 = Instant::now();
    let por_hilo = TOTAL.div_ceil(hilos as u64);

    std::thread::scope(|s| {
        for h in 0..hilos {
            let (enc, par) = (encontrados.clone(), parar.clone());
            let desde = h as u64 * por_hilo;
            let hasta = (desde + por_hilo).min(TOTAL);
            s.spawn(move || trabaja(desde, hasta, &enc, &par));
        }
    });

    (encontrados.load(Relaxed), t0.elapsed().as_secs_f64())
}

fn main() {
    let nucleos = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    println!("Contar múltiplos de 7 en [0, {TOTAL}).  Núcleos disponibles: {nucleos}\n");
    println!("| hilos | encontrados | tiempo | aceleración | ideal |");
    println!("|---:|---:|---:|---:|---:|");

    let (_, base) = corre(1);
    println!("| {:>5} | {:>11} | {:>5.2}s | {:>5.1}× | {:>4}× |", 1, "—", base, 1.0, 1);
    for &h in &[2usize, 4, 8, 12, nucleos] {
        if h <= 1 {
            continue;
        }
        let (enc, dt) = corre(h);
        println!("| {:>5} | {:>11} | {:>5.2}s | {:>5.1}× | {:>4}× |", h, enc, dt, base / dt, h);
    }

    println!("\n- 'aceleración' = cuánto más rápido que con 1 hilo.  'ideal' = el número de hilos.");
    println!("- '{nucleos}' es el número de hilos lógicos. Un Ryzen 9 9900X tiene 12 núcleos");
    println!("  FÍSICOS y 2 hilos por núcleo (SMT), de ahí los 24 lógicos.");
    println!("- Hasta los núcleos físicos (~12) la aceleración sube casi como el ideal.");
    println!("- De 12 a 24 hilos sube poco: el SMT comparte un núcleo real entre dos hilos.");
    println!("- 'encontrados' es idéntico con cualquier número de hilos: el contador atómico no pierde cuentas.");
}
