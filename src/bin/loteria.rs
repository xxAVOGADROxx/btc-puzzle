//! La lotería: busca la clave privada de un puzzle probando trozos aleatorios del rango.
//!
//!   loteria                          # puzzle #71, todos los hilos
//!   loteria --puzzle 14 --sequential # prueba de extremo a extremo con un puzzle resuelto
//!   loteria --bench 20               # mide claves/s durante 20 s y sale
//!   loteria --threads 12
//!   loteria --notify-test            # muestra la notificación de Windows y sale
//!
//! Estadísticas acumuladas en ~/.local/state/btc-puzzle/puzzle-<n>.state
//! Si encuentra la clave la escribe en ~/btc-puzzle-ENCONTRADA-<n>.txt (permisos 600, con
//! fsync), avisa con una notificación de Windows y se para.  Mientras ese archivo exista, al
//! arrancar no busca: vuelve a avisar y sale.  Muévelo a otro sitio para seguir jugando.

use btc_puzzle::address::{compressed, h160_from_address, hash160};
use btc_puzzle::point::mul_g;
use btc_puzzle::random_u128;
use btc_puzzle::walk::Walker;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Puzzles conocidos: (n, dirección).  El #14 está resuelto (clave 0x2930) y sirve de prueba.
const PUZZLES: &[(u32, &str)] = &[
    (14, "1ErZWg5cFCe4Vw5BzgfzB74VNLaXEiEkhk"),
    (71, "1PWo3JeB9jrGwfHDNpdGK54CRas7fsVzXU"),
    (72, "1JTK7s9YVYywfm5XUH7RNhHJH1LshCaRFR"),
    (73, "12VVRNPi4SJqUTsp6FmqDqY5sGosDtysn4"),
];

const BLOCK: usize = 1024; // puntos por inversión por lotes
const CHUNK: u128 = 1 << 24; // claves consecutivas por trozo aleatorio (~16.7 M)

struct Args {
    bits: u32,
    address: String,
    threads: usize,
    sequential: bool,
    bench: Option<u64>,
    notify_test: bool,
}

fn parse_args() -> Args {
    let mut a = Args {
        bits: 71,
        address: String::new(),
        threads: std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1),
        sequential: false,
        bench: None,
        notify_test: false,
    };
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    let val = |i: usize| argv.get(i + 1).cloned().unwrap_or_else(|| die("falta un valor"));
    while i < argv.len() {
        match argv[i].as_str() {
            "--puzzle" | "--bits" => { a.bits = val(i).parse().unwrap_or_else(|_| die("n inválido")); i += 1 }
            "--address" => { a.address = val(i); i += 1 }
            "--threads" => { a.threads = val(i).parse().unwrap_or_else(|_| die("hilos inválidos")); i += 1 }
            "--bench" => { a.bench = Some(val(i).parse().unwrap_or_else(|_| die("segundos inválidos"))); i += 1 }
            "--sequential" => a.sequential = true,
            "--notify-test" => a.notify_test = true,
            "-h" | "--help" => { println!("{}", include_str!("loteria.rs").lines().take(14).map(|l| l.trim_start_matches("//!")).collect::<Vec<_>>().join("\n")); std::process::exit(0) }
            o => die(&format!("opción desconocida {o}")),
        }
        i += 1;
    }
    if a.address.is_empty() {
        a.address = PUZZLES.iter().find(|p| p.0 == a.bits).map(|p| p.1.to_string())
            .unwrap_or_else(|| die("puzzle sin dirección conocida: usa --address"));
    }
    if !(2..=127).contains(&a.bits) {
        die("n debe estar entre 2 y 127");
    }
    a
}

fn die(msg: &str) -> ! {
    eprintln!("error: {msg}");
    std::process::exit(2)
}

struct Shared {
    target: [u8; 20],
    keys: AtomicU64,
    stop: AtomicBool,
    found: Mutex<Option<u128>>,
}

/// Prueba las claves s, s+1, …, s+len-1.
fn scan(s: u128, len: u128, w: &mut Walker, out: &mut Vec<Option<btc_puzzle::point::Affine>>, sh: &Shared) {
    let check = |k: u128, p: &Option<btc_puzzle::point::Affine>| {
        if let Some(a) = p {
            if hash160(&compressed(a)) == sh.target {
                *sh.found.lock().unwrap() = Some(k);
                sh.stop.store(true, Relaxed);
            }
        }
    };
    let mut base = mul_g(s);
    check(s, &base);
    let mut done: u128 = 1;
    while done < len && !sh.stop.load(Relaxed) {
        w.next_block(base, out);
        let n = (len - done).min(BLOCK as u128) as usize;
        for (i, p) in out[..n].iter().enumerate() {
            check(s + done + i as u128, p);
        }
        base = out[BLOCK - 1];
        done += n as u128;
        sh.keys.fetch_add(n as u64, Relaxed);
    }
}

fn state_path(bits: u32) -> PathBuf {
    let base = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap()).join(".local/state"));
    base.join("btc-puzzle").join(format!("puzzle-{bits}.state"))
}

/// (claves probadas, segundos) acumulados de sesiones anteriores.
fn load_state(path: &PathBuf) -> (u128, u64) {
    let s = std::fs::read_to_string(path).unwrap_or_default();
    let get = |k: &str| s.lines().find_map(|l| l.strip_prefix(k)).and_then(|v| v.trim().parse().ok());
    (get("claves=").unwrap_or(0), get("segundos=").unwrap_or(0) as u64)
}

fn save_state(path: &PathBuf, keys: u128, secs: u64) {
    let _ = std::fs::create_dir_all(path.parent().unwrap());
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, format!("claves={keys}\nsegundos={secs}\n")).is_ok() {
        let _ = std::fs::rename(tmp, path);
    }
}

fn found_path(bits: u32) -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap()).join(format!("btc-puzzle-ENCONTRADA-{bits}.txt"))
}

/// Escribe el archivo con permisos 600 desde el primer byte y fuerza que llegue al disco
/// (fsync del archivo y de la carpeta), para que un apagón justo después no lo pierda.
fn write_found(path: &PathBuf, msg: &str) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(path)?;
    f.write_all(msg.as_bytes())?;
    f.sync_all()?;
    if let Some(dir) = path.parent() {
        std::fs::File::open(dir)?.sync_all()?;
    }
    Ok(())
}

fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            s.push(if i <= c.len() { T[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    s
}

/// Notificación "toast" de Windows lanzada desde WSL.  Nunca incluye la clave.
/// Si no estamos en WSL o falla, sólo queda el aviso en el log.
fn notify_windows(title: &str, body: &str) {
    const PS: &str = "/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe";
    let esc = |s: &str| s.replace('\'', "''");
    let script = format!(
        "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null\n\
         $x = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02)\n\
         $t = $x.GetElementsByTagName('text')\n\
         $t[0].AppendChild($x.CreateTextNode('{}')) | Out-Null\n\
         $t[1].AppendChild($x.CreateTextNode('{}')) | Out-Null\n\
         $n = [Windows.UI.Notifications.ToastNotification]::new($x)\n\
         $id = '{{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}}\\WindowsPowerShell\\v1.0\\powershell.exe'\n\
         [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($id).Show($n)",
        esc(title), esc(body)
    );
    // -EncodedCommand = base64 de UTF-16LE: evita todos los problemas de comillas y tildes.
    let utf16: Vec<u8> = script.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    let ok = std::process::Command::new(PS)
        .args(["-NoProfile", "-NonInteractive", "-EncodedCommand", &base64(&utf16)])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if !ok {
        eprintln!("(no pude mostrar la notificación de Windows)");
    }
}

fn human(x: f64) -> String {
    let units = [(1e18, "E"), (1e15, "P"), (1e12, "T"), (1e9, "G"), (1e6, "M"), (1e3, "k")];
    units.iter().find(|u| x >= u.0).map(|u| format!("{:.2} {}", x / u.0, u.1)).unwrap_or(format!("{x:.0} "))
}

fn main() {
    let args = parse_args();
    let target = h160_from_address(&args.address).unwrap_or_else(|e| die(&e));
    let fpath = found_path(args.bits);

    if args.notify_test {
        notify_windows("Lotería BTC: prueba", &format!("Así se verá el aviso del puzzle #{}.", args.bits));
        return;
    }
    // Ya ganamos antes: no gastar luz buscando; recordarlo en cada arranque.
    if args.bench.is_none() && fpath.exists() {
        println!("¡¡¡ya ENCONTRADA!!!  la clave está en {}  —  no busco.", fpath.display());
        println!("Lee journal/06-la-loteria.md (front-running) antes de moverla.  Para volver a jugar, mueve ese archivo.");
        notify_windows(
            &format!("¡Lotería BTC: puzzle #{} ENCONTRADO!", args.bits),
            &format!("La clave está en {} (WSL). No la gastes sin leer el capítulo 6.", fpath.display()),
        );
        return;
    }
    let lo: u128 = 1 << (args.bits - 1);
    let width: u128 = lo; // [2^(n-1), 2^n)
    let sequential = args.sequential || width < CHUNK * 64;
    let sh = Arc::new(Shared { target, keys: AtomicU64::new(0), stop: AtomicBool::new(false), found: Mutex::new(None) });

    let spath = state_path(args.bits);
    let (prev_keys, prev_secs) = if args.bench.is_some() { (0, 0) } else { load_state(&spath) };
    println!(
        "lotería puzzle #{}  {}\n  rango [2^{}, 2^{})  = {:.3e} claves  ·  {} hilos  ·  modo {}\n  historial: {} claves en {} h",
        args.bits, args.address, args.bits - 1, args.bits, width as f64, args.threads,
        if sequential { "secuencial" } else { "trozos aleatorios de 2^24" },
        human(prev_keys as f64), prev_secs / 3600
    );

    let t0 = Instant::now();
    let mut handles = Vec::new();
    for t in 0..args.threads {
        let sh = sh.clone();
        handles.push(std::thread::spawn(move || {
            let mut w = Walker::new(BLOCK);
            let mut out = Vec::with_capacity(BLOCK);
            if sequential {
                let per = width.div_ceil(args.threads as u128);
                let start = lo + per * t as u128;
                let len = per.min(lo + width - start.min(lo + width));
                if len > 0 { scan(start, len, &mut w, &mut out, &sh) }
            } else {
                while !sh.stop.load(Relaxed) {
                    let s = lo + random_u128() % (width - CHUNK);
                    scan(s, CHUNK, &mut w, &mut out, &sh);
                }
            }
        }));
    }

    // Hilo principal: informes y estado.
    let mut last_report = Instant::now();
    let mut last_keys = 0u64;
    let mut report_every = Duration::from_secs(10);
    loop {
        std::thread::sleep(Duration::from_millis(200));
        let finished = handles.iter().all(|h| h.is_finished());
        let elapsed = t0.elapsed();
        let bench_over = args.bench.is_some_and(|b| elapsed.as_secs() >= b);
        if bench_over {
            sh.stop.store(true, Relaxed);
        }
        if last_report.elapsed() >= report_every || finished || sh.stop.load(Relaxed) {
            let keys = sh.keys.load(Relaxed);
            let rate = (keys - last_keys) as f64 / last_report.elapsed().as_secs_f64();
            let total = prev_keys + keys as u128;
            let avg = keys as f64 / elapsed.as_secs_f64();
            let years_full = width as f64 / avg / 3.156e7;
            println!(
                "[{:>7.0}s] {}claves/s (media {}claves/s) · sesión {} · total {} · P(acierto acumulado) = {:.3e} · recorrer todo: {:.3e} años",
                elapsed.as_secs_f64(), human(rate), human(avg), human(keys as f64), human(total as f64),
                total as f64 / width as f64, years_full
            );
            if args.bench.is_none() {
                save_state(&spath, total, prev_secs + elapsed.as_secs());
            }
            last_report = Instant::now();
            last_keys = keys;
            report_every = Duration::from_secs(60);
        }
        if finished || sh.stop.load(Relaxed) {
            break;
        }
    }
    for h in handles {
        let _ = h.join();
    }

    if let Some(k) = *sh.found.lock().unwrap() {
        let f = fpath;
        let msg = format!("puzzle #{}\ndirección {}\nclave privada (hex) {:064x}\n", args.bits, args.address, k);
        if let Err(e) = write_found(&f, &msg) {
            // Último recurso: que no se pierda aunque no se pueda escribir el archivo.
            eprintln!("¡no pude guardar el archivo ({e})!  clave = {k:#x}");
        }
        println!("\n¡¡¡ENCONTRADA!!!  guardada en {}", f.display());
        if args.bits <= 70 {
            println!("clave = {k:#x}"); // puzzles ya resueltos: no hay secreto que proteger
        }
        println!("NO la gastes con una transacción normal: lee journal/06-la-loteria.md (front-running).");
        notify_windows(
            &format!("¡Lotería BTC: puzzle #{} ENCONTRADO!", args.bits),
            &format!("La clave está en {} (WSL). No la gastes sin leer el capítulo 6.", f.display()),
        );
        // Si es la de verdad, no reiniciar en bucle: salir con 0 y dejar el servicio parado.
        std::process::exit(0);
    } else if args.bench.is_none() && sequential {
        println!("rango completo recorrido sin éxito (¿dirección o n equivocados?)");
        std::process::exit(1);
    }
}
