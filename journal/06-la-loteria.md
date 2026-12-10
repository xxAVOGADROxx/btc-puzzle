# 6. La lotería: hacer la búsqueda rápida

> **Objetivo del capítulo:** entender cómo se hace un buscador rápido (dónde se va el
> tiempo y los dos trucos que lo aceleran), cuánto cuesta jugar de verdad, y qué pasaría si
> ganaras. Junta todo lo anterior.
>
> Ejemplo para ejecutar: `cargo run --release --example 06_coste_por_clave`

---

## 6.1 La tarea, recordada

Del capítulo 4: para el #71 solo tenemos la dirección (una huella), así que la única vía es
la fuerza bruta. Por cada clave candidata hay que:

```
k  →  calcular el punto k·G  →  comprimirlo  →  hash160  →  ¿coincide con la dirección?
```

El rango tiene $2^{70}$ claves. Para que valga la pena, cada una de esas vueltas tiene que
ser **lo más barata posible**. Este capítulo es sobre eso.

---

## 6.2 ¿Dónde se va el tiempo? La lista de precios

`cargo run --release --example 06_coste_por_clave` cronometra cada operación en tu PC. En
la última columna, cuánto cuesta cada una **en "multiplicaciones"** (la operación más
barata, 6,6 ns), para comparar:

| operación | ns | en multiplicaciones |
|---|---:|---:|
| multiplicación en $\mathbb{F}_p$ | 6,6 | 1 |
| **inversión** en $\mathbb{F}_p$ (el compañero, cap. 2) | 4103 | **618** |
| suma de puntos (que lleva una inversión) | 4131 | 622 |
| $k \cdot G$ desde cero (doblar y sumar 128 veces) | 1 331 640 | 200 546 |
| SHA-256 | 15,5 | 2,3 |
| RIPEMD-160 | 145 | 22 |

Lo que salta a la vista: **la inversión (el compañero) es carísima**, 618 veces una
multiplicación. Y calcular $k \cdot G$ desde cero es brutal: 200 000 multiplicaciones. Si
hiciéramos eso por cada clave, probaríamos unas 750 por segundo. Inservible.

Los dos trucos del capítulo atacan justo esos dos costos.

---

## 6.3 Truco 1: no calcular $k \cdot G$ desde cero

No necesitamos saltar a una clave cualquiera: las probamos **en fila**, $k, k+1, k+2, \dots$
Y pasar de un punto al siguiente es **una sola suma**:

$$
(k+1) \cdot G = k \cdot G + G.
$$

En vez de 200 000 multiplicaciones por clave, una suma de puntos (622). Ya es 300 veces
mejor. Pero una suma todavía lleva una inversión carísima dentro. Ahí entra el truco 2.

---

## 6.4 Truco 2: una sola inversión para muchas (Montgomery)

Este es el truco bonito. Recuerda que invertir (hallar el compañero) cuesta 618, y
multiplicar solo 1. ¿Y si tenemos que invertir **muchos** números a la vez?

Existe una forma de invertir $n$ números usando **una sola inversión** y unas pocas
multiplicaciones por número. La idea, con 3 números $a, b, c$:

1. Multiplica todos: calcula $a$, luego $ab$, luego $abc$ (los "prefijos").
2. Invierte **solo** el producto total: $(abc)^{-1}$. **Una inversión.**
3. Recupera cada inverso con multiplicaciones:
   - $c^{-1} = (abc)^{-1} \cdot ab$
   - $(ab)^{-1} = (abc)^{-1} \cdot c$, y de ahí $b^{-1} = (ab)^{-1} \cdot a$, $a^{-1} = (ab)^{-1} \cdot b$.

En miniatura, en el reloj de 17 (lo imprime el ejemplo):

```
prefijos: a=3,  ab=15,  abc=5
la única inversión: 5⁻¹ = 7
c⁻¹ = 7·15 → 3     b⁻¹ = 7     a⁻¹ = 6
comprobación: 3·6=1, 5·7=1, 6·3=1  (mod 17)  ✓
```

Invertir 1000 números a lo tonto: 618 000 multiplicaciones. Con Montgomery: 1 inversión +
unas 3000 multiplicaciones $\approx$ 3600. **Casi 170 veces menos.**

### Cómo se usa en la búsqueda

El `Walker` ([src/walk.rs](../src/walk.rs)) procesa las claves **en bloques de 1024**. Para
sumar $G$ a 1024 puntos a la vez, necesita 1024 inversiones... que hace **con una sola**
gracias a Montgomery. Resultado (de la lista de precios):

| operación | ns | en multiplicaciones |
|---|---:|---:|
| siguiente punto con el Walker (bloques de 1024) | 63 | 9,6 |
| **una clave completa** (punto + hash160) | **237** | 36 |

Pasamos de 622 a **~10 multiplicaciones** por punto. Ahora el cuello de botella ya **no** es
la curva, sino **RIPEMD-160** (el hash): es el ~68% del tiempo de cada clave. Por eso las
GPU ganan tanto: hacen miles de hashes en paralelo.

Velocidad final: **~4,2 M claves/s por hilo**; ~44 M/s con 12 hilos, ~72 M/s con 24.

---

## 6.5 ¿Por qué Rust y no Python?

El mismo algoritmo, medido:

| | claves/s |
|---|---:|
| Python (1 hilo) | 82 000 |
| Rust, este repo (1 hilo) | 4 200 000 |
| Rust, 12 hilos | ~44 000 000 |
| GPU optimizada (estimación) | ~3 000 000 000 |

Rust es ~50× más rápido por hilo que Python, y además Python no paraleliza bien (su "GIL"
deja correr un solo hilo a la vez). Para aprender, Python vale; para la lotería, no hay color.

---

## 6.6 La estrategia de búsqueda

Cada hilo repite: elige un punto de partida **al azar** en el rango y prueba las $2^{24}$
(~16 millones) claves siguientes, en fila (para aprovechar el truco 1). Luego otro punto al
azar.

¿Por qué al azar y no dividir el rango en trozos fijos (como en el cap. 7)? Porque la
búsqueda **nunca termina**: así no hay nada que recordar entre apagones, y la probabilidad
de repetir un trozo ya visto es ínfima (el rango es gigante). El contador de progreso se
guarda cada minuto en `~/.local/state/btc-puzzle/puzzle-71.state`.

---

## 6.7 Las probabilidades, sin engaños

Con $R = 44$ M claves/s (12 hilos) y el rango $W = 2^{70} \approx 1{,}18 \times 10^{21}$,
con el PC encendido todo el año:

$$
P(\text{ganar en un año}) \approx \frac{R \cdot (\text{segundos de un año})}{W}
= \frac{44\text{M} \cdot 3{,}16\times10^7}{1{,}18\times10^{21}} \approx \frac{1}{850\,000}.
$$

Las cuentas de dinero (premio 7,1 BTC, BTC a 100 000 USD, luz a 0,15 USD/kWh):

| | 12 hilos | 24 hilos |
|---|---:|---:|
| claves/s | 44 M | 72 M |
| probabilidad en un año | 1 en 850 000 | 1 en 520 000 |
| ganancia esperada al año | ~0,85 USD | ~1,40 USD |
| luz al año (24/7) | ~130 USD | ~200 USD |

Es una lotería con un premio esperado **~150 veces menor que su costo eléctrico**. Está muy
bien para aprender y por diversión; como inversión, no.

---

## 6.8 Si ganaras: el peligro del *front-running*

Esto es lo más importante del capítulo, por si algún día aparece el archivo
`ENCONTRADA`.

Para cobrar tienes que **gastar** desde la dirección del #71. Y aquí está la trampa del
capítulo 5: una transacción de gasto **incluye la clave pública $K$**. En cuanto la mandas a
la red, queda a la vista de todos en la sala de espera (el *mempool*).

1. Un bot ve tu $K$. Ya no está en la columna "solo dirección": ahora tiene la clave pública.
2. Con el canguro (cap. 4), encontrar $k$ a partir de $K$ en un rango de $2^{70}$ son
   $\approx 2^{35}$ pasos: **segundos** en una GPU.
3. El bot arma su propia transacción que manda tus monedas a **su** cuenta, pagando una
   comisión más alta. Los mineros eligen la que más paga: la suya.

Es decir: publicar la transacción normal es como gritar la combinación de la caja fuerte en
medio de la calle justo antes de abrirla. **Qué hacer:** no mandarla a la red pública, sino
entregarla **directo a un pool de minería** que acepte transacciones privadas (MARA
Slipstream es el conocido), para que $K$ no se vea hasta que el bloque ya esté minado.

Por eso la lotería no hace nada automático: solo guarda la clave en un archivo con permisos
600 y te avisa. **El cobro lo diseñas tú con calma, offline.**

---

## 6.9 Resumen

1. La inversión (618) y $k\cdot G$ desde cero (200 000) son los costos que matan.
2. **Truco 1:** probar claves en fila, $(k+1)G = kG + G$: una suma en vez de un $k\cdot G$.
3. **Truco 2 (Montgomery):** invertir un bloque entero con **una sola** inversión.
4. Con ambos, cada clave cuesta ~36 multiplicaciones; el cuello pasa a ser el hash (~68%).
5. 12 hilos: ~44 M/s, 1 en 850 000 al año, ~130 USD de luz. Es diversión, no inversión.
6. Al cobrar se publica $K$: hazlo vía un pool privado o te roban el premio (*front-running*).

---

## 6.10 Ejercicios (soluciones al final)

1. Si invertir cuesta 618 y multiplicar 1, ¿cuántas "multiplicaciones" cuesta invertir 100
   números por separado? ¿Y con Montgomery (1 inversión + ~3 multiplicaciones por número)?
2. ¿Por qué el `Walker` trabaja en bloques en vez de clave por clave?
3. Con 24 hilos ganarías el doble de velocidad que con 12, pero en la tabla 6.7 la
   probabilidad no se dobla exacta (520 000 vs 850 000). ¿Por qué más o menos sí se dobla?
4. ¿Por qué gastar el premio del #71 de forma normal es peligroso, pero no lo sería el #140?
   (Pistas: cap. 4 y cap. 5.)

---

## Soluciones

1. Por separado: $100 \times 618 = 61\,800$. Con Montgomery: $618 + 100\times3 \approx 918$.
   Unas **67 veces menos**.
2. Para usar el truco de Montgomery: invertir 1024 denominadores de golpe con una sola
   inversión. Clave por clave no se podría compartir esa inversión.
3. La probabilidad es (velocidad × tiempo) / rango: es **proporcional a la velocidad**. El
   doble de velocidad ≈ el doble de probabilidad (los redondeos de la tabla la despeinan un poco).
4. Al gastar se publica $K$. El #71 pasa de "imposible" (solo hash) a "segundos con canguro":
   un bot te roba. El #140 ya tenía $K$ pública desde 2019, así que gastarlo no revela nada nuevo.

## Para profundizar

- **Daniel J. Bernstein & Tanja Lange**, sobre el *truco de Montgomery* para inversión por lotes.
- El código: `src/walk.rs` (`batch_invert` y el `Walker`), `src/bin/loteria.rs` (`scan`).
- Sobre el *front-running* de los puzzles: busca los relatos de cuando se resolvió el #66 (2024).
