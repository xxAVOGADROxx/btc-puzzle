# 8. Paralelismo en Haskell: los tres enemigos

> **Objetivo del capítulo:** ver con números reales por qué escribir `parMap` no basta para
> ir más rápido. En cuatro experimentos con el mismo programa aparecen, uno por uno, los
> tres enemigos del paralelismo: **el balance, la memoria y la granularidad**.
>
> Proyecto de pruebas: `~/code/haskell/parallel` (ejecutable `parallel-playground`).

---

## 8.1 La promesa de Haskell

En Rust (capítulo 7) había que repartir el trabajo a mano: hilos, contadores atómicos,
banderas de parada. En Haskell puro basta con cambiar una palabra:

```haskell
xs = map        fib [30..38]   -- secuencial
ys = parMap rpar fib [30..38]  -- en paralelo (mejor: rseq, ver §8.3)
```

`parMap rseq f lista` crea una **chispa** (*spark*) por cada elemento: una nota que dice
"esto se puede calcular en otro núcleo si hay uno libre". El runtime de GHC reparte las
chispas entre los núcleos que le hayas dado.

Lo que Haskell **garantiza**: `xs` e `ys` dan **exactamente el mismo resultado**. Como las
funciones son puras, no hay carreras de datos posibles. Si dieran distinto, sería un bug.

Lo que Haskell **no garantiza**: que `ys` sea más rápido. Eso depende de tres cosas que
el compilador no puede decidir por ti, y que vamos a encontrar a base de experimentos.

---

## 8.2 Cómo compilar y medir

En el `.cabal`, dentro del `executable`:

```
ghc-options: -O2 -threaded -rtsopts
```

- `-threaded`: usa el runtime que sabe trabajar con varios núcleos. Sin esto, `parMap`
  nunca usa más de uno.
- `-rtsopts`: permite pasar opciones al runtime al ejecutar (`+RTS ... -RTS`).

### Por qué ejecutar el binario directamente y no `cabal run`

```bash
$(cabal list-bin parallel-playground) +RTS -N12 -s
```

- `cabal list-bin parallel-playground` imprime la **ruta** del ejecutable ya compilado
  (algo como `dist-newstyle/build/.../parallel-playground`).
- `$( ... )` la sustituye en la línea, así que la shell ejecuta **tu programa directamente**.

`cabal run`, en cambio, primero arranca cabal: lee el `.cabal`, resuelve el plan de
dependencias, revisa si algún archivo cambió (y si cambió, **recompila sin avisar**) y solo
después lanza tu programa. Ese arranque cuesta del orden de **0,3–0,5 s**.

| | `cabal run` | binario directo |
|---|---|---|
| Recompila si cambiaste el código | sí | no (hay que hacer `cabal build` antes) |
| Tiempo extra de arranque | ~0,4 s | 0 |
| Necesita `--` antes de `+RTS` | sí | no |
| Sirve para medir con `time` | no, si tu programa tarda menos de varios segundos | sí |

Cuando el programa tarda 0,03 s, medir con `time cabal run` es medir **a cabal**, no a tu
programa. Regla práctica: **edita → `cabal build` → ejecuta el binario.**

(Las estadísticas de `-s` las mide tu propio programa por dentro, así que esas sí salen
bien con cualquiera de los dos. Lo que se contamina es el `real` de `time`.)

### Las opciones del runtime que usamos

| Opción | Qué hace |
|---|---|
| `-N12` | usar 12 núcleos (`-N` solo = todos los lógicos, 24 en este PC) |
| `-s` | al terminar, imprimir tiempos, memoria, recolector y chispas |
| `-A64m` | tamaño del *nursery* por núcleo (ver §8.5) |
| `-qg` | recolector de basura con **un solo hilo** (ver §8.5) |

### Cómo leer `-s`

```
   4,230,490,472 bytes allocated in the heap     ← cuánta memoria se creó en total
  SPARKS: 18 (16 converted, ..., 2 fizzled)      ← chispas creadas / ejecutadas en paralelo
  MUT     time    0.941s  (  0.443s elapsed)     ← tu cálculo
  GC      time    0.318s  (  0.166s elapsed)     ← el recolector de basura
  Total   time    1.266s  (  0.620s elapsed)     ← todo
```

- El primer número (`0.941s`) es **tiempo de CPU sumado** de todos los núcleos.
- El que va entre paréntesis (`elapsed`) es **tiempo de reloj**: lo que esperas tú.
  Ese es el que hay que comparar.
- `converted`: chispas que otro núcleo ejecutó de verdad. `fizzled`: chispas que el hilo
  principal ya había resuelto antes de que nadie las tomara (normal, no es error).
- `SPARKS: 0` significa que **no se ejecutó nada en paralelo**.

---

## 8.3 Los cuatro experimentos

Todos en el Ryzen 9 9900X (12 núcleos físicos, 24 lógicos), comparando el **mismo binario**
con `-N1` (un núcleo) y `-N12` (doce). Tiempos `elapsed` de `-s`.

### Experimento 1: `map` secuencial con 12 núcleos (enemigo: la coordinación)

Programa: solo `print (sum xs)`, con `fib` memoizada sobre `Integer`.

| | -N1 | -N12 |
|---|---:|---:|
| SPARKS | 0 | 0 |
| GC elapsed | 0,004 s | **0,378 s** |
| Total elapsed | **0,560 s** | 1,460 s |
| Parallel GC work balance | — | 2,54 % |

`SPARKS: 0`: un `map` normal no crea chispas, así que darle 12 núcleos no lo acelera.
Pero lo **frena 2,6×**: con `-N12` el recolector de basura es paralelo, y en cada una de las
1007 recolecciones despierta a 12 hilos para limpiar juntos una memoria diminuta. Un
balance de 2,54 % (100 % sería perfecto) quiere decir que casi todos esperaban sin hacer nada.

> **Lección:** coordinar cuesta. Si no hay trabajo que repartir, solo pagas el costo.

### Experimento 2: `parMap` con `Integer` (enemigo: la memoria)

Programa: solo `print (sum ys)`, `fib` ingenua (exponencial) sobre `Integer`, lista `[30..38]`.

| | -N1 | -N12 |
|---|---:|---:|
| SPARKS | 18 (0 converted) | 18 (**16 converted**) |
| bytes allocated | 4,23 GB | 4,23 GB |
| MUT elapsed | 0,533 s | **0,443 s** |
| GC elapsed | 0,004 s | **0,166 s** |
| Total elapsed | **0,540 s** | 0,620 s |

Ahora sí hay paralelismo (16 chispas convertidas), y el cálculo baja de 0,533 a 0,443 s.
Pero el total **sube**, porque el recolector pasa de 0,004 a 0,166 s.

El culpable son los **4,23 GB** de memoria temporal. `Integer` es un entero de tamaño
ilimitado: cada suma crea un objeto nuevo en el *heap*. Cuando se llena la zona de memoria
nueva, el recolector **para a todos los núcleos a la vez** para limpiar. Con 12 núcleos
creando basura a toda velocidad, eso ocurre cientos de veces, y cada vez los 12 se frenan,
se sincronizan y vuelven a arrancar.

Además, la mejora del cálculo es pequeña (1,2×) por el **balance**: `fib` crece como
$\varphi^n \approx 1{,}618^n$, así que `fib 38` sola es ~38 % de todo el trabajo. Mientras un
núcleo calcula `fib 38`, los demás terminan los números pequeños y se quedan esperando.
El tiempo total nunca baja de lo que tarda la tarea más grande (ley de Amdahl).

> **Lección:** en Haskell, la presión sobre la memoria (el GC) puede comerse toda la
> ganancia. Y si las tareas son de tamaños muy distintos, manda la más grande.

### Experimento 3: `Int`, tareas iguales, medido con `cabal run` (enemigo: la granularidad)

Cambios: `fib :: Int -> Int` (sin basura) y `replicate 24 32` (24 tareas idénticas).
Medido con `time cabal run -v0 -- +RTS -N12 -A64m`:

| | -N1 -A64m | -N12 -A64m |
|---|---:|---:|
| real | **0,153 s** | 0,543 s |
| sys | 0,012 s | 0,189 s |

Otra vez "más lento con 12". Pero ahora el cálculo es tan corto (~0,1 s) que el tiempo lo
dominan los **costos fijos de arrancar**: el arranque de cabal, despertar 12 hilos y, sobre
todo, `-A64m` con 12 núcleos = **768 MB** de memoria que el sistema operativo tiene que
entregar antes de empezar (ese es el `sys 0,189 s`). Con `Int` ya no hay basura, así que
`-A64m` solo cuesta y no aporta nada.

> **Lección:** paralelizar solo compensa cuando el trabajo es mucho más grande que el
> costo de arrancar y repartir.

### Experimento 4: el mismo programa, bien medido

Sin `-A64m`, ejecutando el binario directamente:

| | -N1 | -N12 |
|---|---:|---:|
| bytes allocated | 110 KB | 262 KB |
| SPARKS | 48 (0 converted) | 48 (**46 converted**) |
| MUT elapsed | 0,128 s | **0,019 s** |
| Total elapsed | 0,130 s | **0,030 s** |
| memoria en uso | 6 MiB | 62 MiB |

Por fin:

- **Basura:** de 4,23 GB a 110 KB. `Int` vive en registros del procesador y no toca el heap.
- **Cálculo:** de 0,128 a 0,019 s, **6,7× más rápido** con 12 núcleos.
- **Total:** 4,3×. La diferencia con 6,7× es el arranque fijo del runtime (despertar hilos,
  reservar un nursery por núcleo: fíjate en 6 → 62 MiB), que con un cálculo de 0,02 s
  todavía pesa.

¿Por qué 6,7× y no 12×? Porque 0,13 s de trabajo es aún poco para repartir y porque
24 tareas entre 12 núcleos son 2 rondas, sin margen para compensar a un núcleo que tarde
más. Con más trabajo el reparto mejora: lo vemos en el experimento 5.

### ¿Por qué 48 chispas si hay 24 tareas?

No es que se evalúe dos veces (el `main` tiene un solo `print`). Es **`parMap rpar`**.
`parMap s` ya crea una chispa por elemento por su cuenta; el argumento `s` solo dice
**cuánto evaluar dentro** de esa chispa. Si le pasas `rpar`, dentro de cada chispa se crea
**otra** chispa: 2 por elemento. Por eso el experimento 2 tenía 18 = 2 × 9 y este 48 = 2 × 24.

Comprobado con el mismo programa:

| estrategia | SPARKS |
|---|---|
| `parMap rpar fib (replicate 24 25)` | 48 |
| `parMap rseq fib (replicate 24 25)` | **24** |

La forma idiomática es `parMap rseq` (evalúa hasta el primer constructor: suficiente para
un `Int`) o `parMap rdeepseq` (evalúa todo, necesario para listas, árboles o tuplas).
La chispa sobrante es barata y aquí no cambia el tiempo, pero es trabajo inútil.

### Experimento 5: trabajo de verdad (`fib 38`, `parMap rseq`)

Cambios: `replicate 24 38` (unas 18 veces más trabajo que `fib 32`) y `parMap rseq`
(una chispa por tarea, ver arriba). Resultado: 24 × `fib 38` = 24 × 39 088 169 = 938 116 056 ✓.

| | -N1 | -N12 |
|---|---:|---:|
| bytes allocated | 143 KB | 295 KB |
| SPARKS | 24 (0 converted, 24 fizzled) | 24 (**23 converted**, 1 fizzled) |
| MUT time (CPU sumada) | 2,209 s | 2,624 s |
| MUT elapsed | 2,268 s | **0,269 s** |
| Total elapsed | 2,270 s | **0,280 s** |
| GC | 0,000 s | 0,000 s |

- **Aceleración: 8,4× en el cálculo, 8,1× en total.** Ahora el arranque fijo (~0,01 s)
  es despreciable frente a 0,27 s de trabajo: la granularidad ya no estorba.
- **Basura y GC: cero.** Con `Int`, la memoria ya no es un enemigo.
- **Chispas: exactamente 24**, y 23 las tomaron otros núcleos. La que quedó "fizzled"
  la hizo el hilo principal, que también trabaja.

¿Por qué 8,4× y no 12×? Dos razones que se ven en la tabla:

1. **El turbo baja con todos los núcleos encendidos.** La CPU sumada sube de 2,209 s a
   2,624 s: cada `fib 38` tardó ~0,092 s con un núcleo y ~0,109 s con doce (+19 %). Con un
   solo núcleo activo, el Ryzen sube ese núcleo a su frecuencia máxima; con doce,
   reparte la potencia y el calor, y todos van algo más lentos. Ningún código lo evita.
2. **Rondas enteras.** 24 tareas / 12 núcleos = 2 rondas. Lo ideal sería
   2 × 0,109 = 0,219 s; se midió 0,269 s. La diferencia son núcleos que acaban antes y
   esperan al último de su ronda (un poco de **balance** otra vez).

Un dato bonito: $2{,}624 / 0{,}269 \approx 9{,}75$. De media hubo casi **10 núcleos
calculando a la vez**; en el experimento 2 eran ~2.

#### Los cinco experimentos juntos

| # | Programa | -N1 | -N12 | Aceleración | Enemigo |
|---|---|---:|---:|---:|---|
| 1 | `map`, `Integer` | 0,560 s | 1,460 s | 0,4× | coordinación (GC paralelo) |
| 2 | `parMap`, `Integer`, `[30..38]` | 0,540 s | 0,620 s | 0,9× | memoria + balance |
| 3 | `Int`, 24 × `fib 32`, `cabal run -A64m` | 0,153 s | 0,543 s | 0,3× | granularidad (arranque) |
| 4 | `Int`, 24 × `fib 32`, binario | 0,130 s | 0,030 s | 4,3× | granularidad (algo) |
| 5 | `Int`, 24 × `fib 38`, `rseq` | 2,270 s | 0,280 s | **8,1×** | turbo + rondas |

(Experimento 3 medido con `time`, el resto con el `Total elapsed` de `-s`.)

---

## 8.4 Resumen: los tres enemigos

| Enemigo | Síntoma en `-s` | Remedio |
|---|---|---|
| **Balance** | `MUT elapsed` baja poco aunque haya chispas convertidas | tareas de tamaño parecido; más tareas que núcleos |
| **Memoria** | `bytes allocated` enorme, `GC elapsed` crece con `-N` | tipos sin caja (`Int`, `Double`), estructuras estrictas, `-A` más grande |
| **Granularidad** | tiempo total diminuto; `-N12` igual o peor que `-N1` | trabajo más grande por chispa (agrupar en trozos: `parListChunk`) |

Es exactamente lo mismo que pasa en Rust, en C con OpenMP y en una GPU. Cambia el
lenguaje; los tres enemigos no.

---

## 8.5 Los dos flags del recolector: `-A` y `-qg`

### Cómo recoge basura GHC

GHC usa un recolector **generacional**. La idea: casi todos los objetos mueren jóvenes
(el resultado intermedio de una suma se usa una vez y se tira).

- Los objetos nuevos se crean en el **nursery** (la guardería): un trozo de memoria por
  núcleo, donde crear un objeto es solo avanzar un puntero. Rapidísimo.
- Cuando el nursery se llena, hay una **recolección menor** (*Gen 0*): se copian a otra zona
  los pocos objetos que siguen vivos, y el nursery queda vacío para volver a empezar.
- Lo que sobrevive varias veces pasa a la **generación vieja** (*Gen 1*), que se limpia rara vez.

En el experimento 2 con `-N1`: 4,23 GB creados ÷ 1007 recolecciones ≈ **4 MB por
recolección**. Ese es el tamaño por defecto del nursery.

El detalle clave para el paralelismo: en GHC 9.6 una recolección, aunque sea menor,
**detiene a todos los núcleos** (*stop-the-world*). Más recolecciones = más paradas de todos.

### `-A`: el tamaño del nursery

`-A64m` pone el nursery en 64 MB **por núcleo** en lugar de 4 MB.

| | Nursery pequeño (4 MB) | Nursery grande (64 MB) |
|---|---|---|
| Recolecciones | muchas | ~16 veces menos |
| Paradas de todos los núcleos | muchas | pocas |
| Memoria reservada con `-N12` | 48 MB | **768 MB** |
| Cabe en la caché del procesador | sí, casi | no |

**Cuándo ayuda:** programas que crean muchísima basura y corren en muchos núcleos
(el experimento 2). Menos recolecciones = menos veces que los 12 núcleos se paran.

**Cuándo no vale la pena:**

1. **Programas cortos.** Los 768 MB hay que pedírselos al sistema operativo al arrancar,
   y eso cuesta tiempo (el `sys` del experimento 3). Si el cálculo entero dura 0,1 s, ese
   costo fijo pesa más que lo que ahorras.
2. **Programas que no crean basura.** Con `Int`, `bytes allocated` es 110 KB: nunca se
   llena ni el nursery de 4 MB. Agrandarlo no ahorra ninguna recolección; solo gasta memoria.
3. **La caché.** Un nursery de 4 MB cabe casi entero en la caché del procesador, así que
   escribir objetos nuevos es rápido. Uno de 64 MB no cabe: cada objeto nuevo cae en
   memoria "fría", más lenta. En algunos programas, por esto, `-A` grande es **peor**.

Regla: mira `bytes allocated` y `GC elapsed` en `-s`. Si el GC es una parte grande del
total, prueba `-A16m`, `-A64m`… y quédate con lo que mida mejor.

### `-qg`: recolector de un solo hilo

Con `-N12`, por defecto el recolector también es **paralelo**: en cada recolección
despierta a los 12 hilos para que limpien juntos. Eso compensa cuando hay mucha memoria
viva que copiar. Cuando hay poca (casi siempre en el nursery), los 12 hilos pasan más
tiempo sincronizándose que limpiando. Eso es lo que mide la línea:

```
Parallel GC work balance: 2.54% (serial 0%, perfect 100%)
```

2,54 % quiere decir que, del trabajo de limpieza, casi todo lo hizo un solo hilo mientras
los otros 11 esperaban.

`-qg` apaga el recolector paralelo: limpia **un solo hilo**, sin despertar a nadie. Tus
chispas siguen corriendo en 12 núcleos; solo la limpieza es secuencial.

| | GC paralelo (por defecto con `-N`) | `-qg` |
|---|---|---|
| Hilos que limpian | todos | 1 |
| Costo de sincronizar | alto, en cada recolección | ninguno |
| Bueno cuando | mucha memoria viva (heaps grandes) | poca memoria viva, muchas recolecciones pequeñas |

Si el balance sale bajo (menos de ~30 %), `-qg` suele ganar. Existe un punto intermedio,
`-qn4`, que usa solo 4 hilos para recoger.

---

## Ejercicios

1. Con `-N1`, el experimento 2 dice `SPARKS: 18 (0 converted, ..., 17 fizzled)`. ¿Por qué
   hay chispas si solo hay un núcleo, y por qué ninguna se convierte?
2. En el experimento 2, `MUT time 0.941s (0.443s elapsed)` con `-N12`. ¿Qué significa que
   el primer número sea mayor que el segundo? ¿Cuántos núcleos, de media, estuvieron
   ocupados?
3. Si cambias la lista a `replicate 100000 10` (cien mil tareas diminutas), ¿qué esperas
   ver en `SPARKS` y en el tiempo con `-N12`?
4. Tienes un programa que tarda 30 s, crea 200 GB de basura y el GC es el 40 % del
   tiempo con `-N12`. ¿Qué dos flags probarías primero?

## Soluciones

1. `parMap` crea las chispas igual, sin saber cuántos núcleos habrá. Con `-N1` no hay
   ningún otro núcleo que las tome, así que el hilo principal acaba calculando cada valor
   él mismo cuando lo necesita, y la chispa queda "fizzled" (ya resuelta).
2. El primer número suma el tiempo de CPU de todos los núcleos; el segundo es el tiempo de
   reloj. $0{,}941 / 0{,}443 \approx 2{,}1$: de media, solo unos 2 núcleos de los 12
   estuvieron calculando. El resto esperaba (a `fib 38`, o al recolector).
3. Muchas chispas `overflowed` o `fizzled` (el depósito de chispas tiene un límite y cada
   `fib 10` es más barato que la propia chispa), y un tiempo igual o peor que con `-N1`.
   Remedio: agrupar, por ejemplo con `parListChunk 1000 rdeepseq`, para que cada chispa
   haga mil `fib 10`.
4. `-A64m` (menos recolecciones, y aquí el programa es largo, así que la reserva inicial no
   pesa) y `-qg` o `-qn4` si el `Parallel GC work balance` sale bajo. Y luego mirar el
   código: 200 GB de basura suele indicar `Integer`, listas perezosas o tuplas que se
   podrían evitar.

## Para profundizar

- **Simon Marlow**, *Parallel and Concurrent Programming in Haskell* (O'Reilly, gratis en
  línea). Capítulos 2 y 3: `Eval`, `rpar`/`rseq`, estrategias, granularidad, y cómo leer
  `-s` y ThreadScope.
- **GHC User's Guide**, sección *Running a compiled program* → *RTS options to control the
  garbage collector*: la lista completa (`-A`, `-n`, `-qg`, `-qn`, `-F`…).
- **ThreadScope**: una herramienta que dibuja qué hizo cada núcleo en cada momento.
  Desde GHC 9.4 no hace falta compilar nada especial: se ejecuta con `+RTS -l` y se abre
  el archivo `.eventlog` que genera. Hace visibles las esperas a
  `fib 38` y las paradas del GC.
