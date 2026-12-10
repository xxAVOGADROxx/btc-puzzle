# 7. Paralelismo en la CPU: muchos hilos a la vez

> **Objetivo del capítulo:** entender cómo la lotería usa los 24 hilos de tu CPU al mismo
> tiempo, y las tres piezas que lo hacen posible sin que los hilos se estorben: repartir el
> trabajo, contar juntos sin perder cuentas, y parar todos a la vez.
>
> Ejemplo para ejecutar: `cargo run --release --example 07_paralelismo`

---

## 7.1 Núcleos, hilos y por qué importa

Tu procesador (Ryzen 9 9900X) tiene **12 núcleos físicos**: 12 pequeñas CPUs completas,
dentro del mismo chip, que trabajan de verdad al mismo tiempo. Además, cada núcleo puede
llevar **2 hilos** a la vez (una técnica llamada SMT o *hyperthreading*), así que el sistema
ve **24 hilos lógicos**.

- Un programa de **1 hilo** usa 1 núcleo. Los otros 11 están parados. Desperdicias el 92%.
- Un programa de **24 hilos** usa toda la máquina.

La lotería es un caso ideal para paralelizar, porque probar una clave **no depende** de
probar otra: cada clave es independiente. A esto se le llama *vergonzosamente paralelo*
(*embarrassingly parallel*): no hay casi nada que coordinar.

---

## 7.2 El experimento

`cargo run --release --example 07_paralelismo` cuenta cuántos múltiplos de 7 hay en un
rango grande, con 1 hilo y con varios, para ver cómo escala. Medido en tu PC:

| hilos | tiempo | aceleración | ideal |
|---:|---:|---:|---:|
| 1 | 2,31 s | 1,0× | 1× |
| 2 | 1,19 s | 1,9× | 2× |
| 4 | 0,63 s | 3,7× | 4× |
| 8 | 0,36 s | 6,4× | 8× |
| 12 | 0,27 s | 8,6× | 12× |
| 24 | 0,22 s | 10,7× | 24× |

Dos lecciones:

- **Hasta 12 hilos**, la aceleración sube casi como el ideal (8,6× con 12). Son los 12
  núcleos **físicos** trabajando de verdad en paralelo.
- **De 12 a 24** sube poco (de 8,6× a 10,7×). El SMT comparte un núcleo real entre dos
  hilos: ayuda, pero no es como tener el doble de núcleos.

> Por eso la lotería corre a ~72 M claves/s con 24 hilos y no a 24× lo de un hilo. Si
> quieres usar el PC para otra cosa mientras juega, con `--threads 12` pierdes muy poco.

---

## 7.3 Pieza 1: repartir el trabajo

La forma más simple es **dividir el rango en trozos iguales**, uno por hilo. Así lo hace el
ejemplo: con 1000 números y 4 hilos, el hilo 0 toma [0, 250), el 1 [250, 500), etc.

```rust
let por_hilo = TOTAL.div_ceil(hilos as u64);     // tamaño de cada trozo
for h in 0..hilos {
    let desde = h as u64 * por_hilo;
    let hasta = (desde + por_hilo).min(TOTAL);
    s.spawn(move || trabaja(desde, hasta, ...));  // lanza el hilo
}
```

`spawn` **lanza** un hilo que empieza a trabajar de inmediato; el bucle lanza los 24 y
luego espera a que todos terminen.

### Por qué la lotería NO reparte así

La lotería no divide el rango en 24 trozos fijos. Cada hilo elige **trozos al azar** (lo
viste cuando preguntaste cómo funciona). ¿Por qué?

- Con trozos fijos, si apagas el PC a mitad, no sabes qué parte quedó sin cubrir.
- Con trozos al azar no hay nada que recordar ni coordinar, y la probabilidad de repetir
  trabajo es despreciable (el rango es gigantesco).

Para una tarea que **termina** (contar múltiplos), repartir en trozos es lo mejor. Para una
búsqueda infinita como la lotería, los trozos al azar son más robustos. El reparto correcto
**depende de la tarea**.

---

## 7.4 Pieza 2: contar juntos sin perder cuentas (átomos)

Los 24 hilos encuentran resultados al mismo tiempo. Si todos suman a la misma variable
normal, pasa algo malo. Sumar `x += 1` son en realidad tres pasos:

```
1. leer x        (digamos vale 100)
2. sumarle 1     (101)
3. guardar x     (101)
```

Si dos hilos hacen esto a la vez, los dos leen 100, los dos calculan 101, los dos guardan
101. **Se perdió una cuenta.** A esto se le llama *condición de carrera* (*race condition*):
el resultado depende de quién llegue primero, y a veces sale mal.

La solución es un **contador atómico** (`AtomicU64`): un tipo especial donde "leer, sumar y
guardar" ocurre de un solo golpe que **nadie puede interrumpir**. Es como una caja con
candado: un hilo la abre, suma, la cierra, y hasta entonces ningún otro la toca.

```rust
encontrados.fetch_add(locales, Relaxed);   // suma atómica, a prueba de carreras
```

### El detalle de rendimiento

Tocar el contador atómico tiene un pequeño coste: obliga a los núcleos a sincronizarse. Si
cada hilo sumara **en cada vuelta** del bucle, se pasarían el tiempo peleándose por la caja.
Por eso tanto el ejemplo como la lotería **cuentan en una variable local** y tocan el
contador compartido **una sola vez** al final del trozo:

```rust
let mut locales = 0;
for n in desde..hasta {
    if interesante(n) { locales += 1; }   // variable local, sin candado, rapidísima
}
encontrados.fetch_add(locales, Relaxed);  // un solo toque compartido
```

Por eso en el experimento el total ("encontrados") sale **idéntico** con 1 o con 24 hilos:
el átomo no pierde ni una cuenta.

> `Relaxed` dice qué garantías de orden necesitamos. Para un simple contador, las mínimas,
> que son las más rápidas. El tema del "orden de memoria" es avanzado; por ahora, para
> contar, `Relaxed` es lo correcto.

---

## 7.5 Pieza 3: parar todos a la vez (la bandera)

Cuando un hilo encuentra la clave, los otros 23 deben **parar**: seguir buscando sería
tirar electricidad. Se usa una **bandera** compartida, un `AtomicBool`:

```rust
// el hilo que encuentra algo:
sh.stop.store(true, Relaxed);

// todos los hilos, en su bucle:
while !sh.stop.load(Relaxed) {
    ... // seguir trabajando
}
```

Es como una bandera roja en una carrera: en cuanto alguien la levanta, todos la ven en su
siguiente vuelta y se detienen. No paran en el mismo instante exacto (cada uno termina su
vuelta actual), pero sí casi de inmediato.

En la lotería hay además un **`Mutex`** (otro candado) alrededor del sitio donde se guarda la
clave encontrada. Un `Mutex` protege datos más grandes que un número: solo un hilo a la vez
puede escribir la clave, para que dos hallazgos simultáneos no se mezclen. Es más lento que
un átomo, pero como encontrar la clave pasa (como mucho) una vez, da igual.

---

## 7.6 Cómo encaja en la lotería

En `src/bin/loteria.rs`, el estado compartido es:

```rust
struct Shared {
    target: [u8; 20],        // la dirección que buscamos (solo se lee)
    keys:   AtomicU64,       // contador de claves probadas (pieza 2)
    stop:   AtomicBool,      // bandera de parada (pieza 3)
    found:  Mutex<Option<u128>>,  // la clave, si aparece (pieza 3)
}
```

Cada hilo ejecuta `scan`: prueba un trozo de claves, suma al contador atómico y mira la
bandera en cada bloque. El hilo principal no busca: cada minuto lee el contador, imprime las
estadísticas y guarda el progreso. Es el mismo patrón del ejemplo, con una tarea de verdad.

---

## 7.7 Resumen

1. Tu CPU tiene 12 núcleos físicos (24 hilos lógicos con SMT). 1 hilo desperdicia el 92%.
2. La búsqueda de claves es *vergonzosamente paralela*: cada clave es independiente.
3. **Repartir:** trozos fijos para tareas que terminan; trozos al azar para la búsqueda infinita.
4. **Contar:** un contador **atómico** evita perder cuentas; se suma local y se vuelca una vez.
5. **Parar:** una **bandera** atómica que todos miran; un **Mutex** protege el dato grande (la clave).
6. La aceleración sube casi lineal hasta los núcleos físicos; el SMT añade poco más.

---

## 7.8 Ejercicios (soluciones al final)

1. En el experimento, ¿por qué de 12 a 24 hilos la aceleración casi no sube?
2. ¿Qué pasaría si cada hilo sumara al contador atómico en **cada** vuelta del bucle en vez
   de una vez al final? Pruébalo y mídelo.
3. ¿Por qué el total de "encontrados" es el mismo con 1 y con 24 hilos, pero el tiempo no?
4. La lotería reparte trozos al azar en vez de dividir el rango en 24. Da una ventaja y una
   desventaja frente al reparto fijo.

---

## Soluciones

1. Porque solo hay **12 núcleos físicos**. Del hilo 13 al 24 no hay núcleos reales libres:
   comparten los 12 vía SMT, que da un extra pequeño, no otro núcleo.
2. Se vuelve **más lento**, a veces incluso más lento que con 1 hilo, porque los núcleos se
   pasan el tiempo sincronizando el acceso al contador en lugar de trabajar (*contención*).
3. El contador atómico no pierde cuentas, así que el resultado es exacto siempre. Lo que
   cambia es **cuántos núcleos** hacen el trabajo a la vez, y eso solo afecta al tiempo.
4. Ventaja: no hay estado que guardar ni coordinar, robusto ante apagones. Desventaja: no
   puedes afirmar "he cubierto exactamente el X% sin repetir"; podrías repetir algún trozo
   (aunque con probabilidad ínfima).

## Para profundizar

- **The Rust Programming Language** ("el libro"), cap. 16: *Fearless Concurrency* (hilos,
  `Mutex`, `Arc`). Gratis en https://doc.rust-lang.org/book/.
- **Mara Bos**, *Rust Atomics and Locks*, gratis en https://marabos.nl/atomics/: átomos,
  `Relaxed` y órdenes de memoria, con todo detalle.
- El código: `examples/07_paralelismo.rs` (de juguete) y `src/bin/loteria.rs` (de verdad).
