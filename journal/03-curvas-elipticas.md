# 3. La curva: puntos en el reloj

> **Objetivo del capítulo:** entender qué es un "punto de la curva", qué significa
> "sumar" dos puntos (es una receta) y por qué eso da una clave privada y una pública.
> Solo necesitas el capítulo 2: el reloj y los compañeros (inversos).
>
> Ejemplo para ejecutar: `cargo run --release --example 03_curva_juguete`

---

## 3.1 Una ecuación y sus soluciones

Bitcoin usa esta ecuación:

$$
y^2 = x^3 + 7
$$

Un **punto** es simplemente un par de números $(x, y)$ que **cumple** la ecuación.
Nada más.

Con números normales hay infinitos puntos y forman una curva que se puede dibujar
(los dibujos de Corbellini, parte 1). Nosotros trabajamos **en el reloj**, así que $x$ e
$y$ solo pueden ser horas del reloj, y la ecuación se comprueba **dando vueltas**.

### ¿Está $(2, 12)$ en la curva, con el reloj de 43?

Se calculan los dos lados por separado, cada uno dando vueltas en el reloj de 43:

```
lado izquierdo:   y² = 12² = 144     144 - 129 = 15     →  15
lado derecho:     x³ + 7 = 8 + 7 = 15                   →  15
```

Los dos lados dan **15**, así que $(2, 12)$ **sí** es un punto de la curva.

### ¿Y $(2, 13)$?

```
lado izquierdo:   13² = 169    169 - 129 = 40   →  40
lado derecho:     2³ + 7 = 15                   →  15
```

$40 \ne 15$, así que $(2, 13)$ **no** está en la curva.

---

## 3.2 Encontrar TODOS los puntos (con un reloj pequeño)

Con un reloj de **13** horas podemos encontrar todos los puntos a mano. La receta es:

1. Para cada $y$ del 0 al 12, apunta cuánto vale $y^2$ en el reloj.
2. Para cada $x$ del 0 al 12, calcula $x^3 + 7$ en el reloj.
3. Cuando $x^3 + 7$ coincide con algún $y^2$, ese $(x, y)$ es un punto.

**Paso 1: los cuadrados en el reloj de 13**

```
y   |  0  1  2  3  4  5  6  7  8  9 10 11 12
y²  |  0  1  4  9  3 12 10 10 12  3  9  4  1
```

(Por ejemplo, $5^2 = 25 = 13 + 12 \to 12$.)

**Paso 2: el lado derecho para cada x**

```
x       |  0  1  2  3  4  5  6  7  8  9 10 11 12
x³ + 7  |  7  8  2  8  6  2  2 12 12  8  6 12  6
```

(Por ejemplo, para $x = 7$: $7^3 + 7 = 350 = 26 \cdot 13 + 12 \to 12$.)

**Paso 3: buscar coincidencias**

El valor 12 aparece como $x^3 + 7$ en $x = 7, 8, 11$, y como $y^2$ en $y = 5$ y $y = 8$.
Los otros valores (7, 8, 2, 6) **no son cuadrados** en este reloj, así que para esas $x$
no hay ningún punto.

La curva entera en el reloj de 13 es:

$$
(7, 5),\; (7, 8),\; (8, 5),\; (8, 8),\; (11, 5),\; (11, 8)
$$

Son solo **6 puntos**, más uno especial que veremos en 3.4.

### Los puntos vienen en parejas

Fíjate en que cada $x$ tiene dos $y$: el 5 y el 8, y $5 + 8 = 13$. Siempre pasa: si
$(x, y)$ está en la curva, también lo está $(x, -y)$, porque $(-y)^2 = y^2$. En el reloj,
$-y$ es $p - y$. Esto se aprovechará en el capítulo 5 para guardar las claves en menos
espacio.

---

## 3.3 Una curva más grande: el reloj de 43

El ejemplo `03_curva_juguete` hace lo mismo con el reloj de **43** y dibuja todos los
puntos (cada ● es un punto; el eje $x$ va hacia la derecha y el $y$ hacia arriba):

```
 40 ····················●···········●·●········
 36 ·······●·····························●····●
 31 ··●·········●················●·············
 25 ·····················●···●··············●··
 22 ·············●·····················●··●····
 21 ·············●·····················●··●····
 18 ·····················●···●··············●··
 12 ··●·········●················●·············
  7 ·······●·····························●····●
  3 ····················●···········●·●········
    x = 0 … 42           (filas vacías omitidas)
```

Se ve la simetría de las parejas: la fila 40 es espejo de la 3 ($40 + 3 = 43$), la 36 de
la 7, etc. Aparte de eso, **no parece una curva**: es una nube de puntos. En el reloj, la
"curva" es solo el nombre de la ecuación.

Hay 30 puntos más el especial: **31 en total**.

---

## 3.4 El punto especial $\mathcal{O}$

Además de los pares $(x, y)$, hay un punto extra que no tiene coordenadas: el **punto en
el infinito**, que se escribe $\mathcal{O}$. Hace el papel del **cero**:

$$
P + \mathcal{O} = P \qquad\text{para cualquier punto } P.
$$

Por ahora basta con saber que existe y que es "el resultado de sumar un punto con su
pareja": $\;(x, y) + (x, -y) = \mathcal{O}$.

---

## 3.5 "Sumar" puntos: una receta

"Sumar" dos puntos **no** es sumar sus números. Es una **receta**: metes dos puntos de
la curva y sale un tercer punto **que también está en la curva**.

### De dónde sale la receta (la idea, sin cuentas)

Con números normales: traza la recta que pasa por $P$ y $Q$. Esa recta corta la curva en
**un tercer punto**. Refléjalo (cambia el signo de su $y$) y eso es $P + Q$. Si $P = Q$, en
lugar de la recta que pasa por dos puntos se usa la **tangente** en $P$.

Los dibujos de Corbellini (parte 1) lo muestran muy bien. En el reloj no se puede
dibujar, pero **las fórmulas que salen de ese dibujo siguen funcionando**, y eso es lo
único que importa.

### La receta

Para calcular $P + Q$ con $P = (x_1, y_1)$ y $Q = (x_2, y_2)$:

**Paso 1, la pendiente $m$:**

$$
m = \frac{y_2 - y_1}{x_2 - x_1} \quad \text{si } P \ne Q,
\qquad\qquad
m = \frac{3 x_1^2}{2 y_1} \quad \text{si } P = Q \text{ (doblar)} .
$$

**Paso 2, la $x$ del resultado:**

$$
x_3 = m^2 - x_1 - x_2
$$

**Paso 3, la $y$ del resultado:**

$$
y_3 = m \cdot (x_1 - x_3) - y_1
$$

Resultado: $P + Q = (x_3, y_3)$. **Todo se calcula en el reloj.**

Fíjate en el paso 1: **hay una división**. Por eso necesitábamos los compañeros del
capítulo 2.

---

## 3.6 Ejemplo completo 1: doblar, $G + G$

Usamos el reloj de 43 y el punto $G = (2, 12)$, que en 3.1 comprobamos que está en la curva.
Como sumamos un punto consigo mismo, usamos la fórmula de doblar.

**Paso 1, la pendiente:**

$$
m = \frac{3 \cdot 2^2}{2 \cdot 12} = \frac{12}{24}
$$

Hay que dividir entre 24, es decir, multiplicar por el compañero de 24.
¿Cuál es? Es **9**, porque $24 \cdot 9 = 216 = 5 \cdot 43 + 1 \to 1$ ✓.

$$
m = 12 \cdot 9 = 108 \to 108 - 86 = \mathbf{22}
$$

**Paso 2:**

$$
x_3 = 22^2 - 2 - 2 = 484 - 4 = 480 \to 480 - 473 = \mathbf{7}
$$

**Paso 3:**

$$
y_3 = 22 \cdot (2 - 7) - 12 = 22 \cdot (-5) - 12 = -122 \to -122 + 129 = \mathbf{7}
$$

Resultado: $\;2G = G + G = (7, 7)$.

**Comprobación** de que está en la curva: $7^2 = 49 \to 6$ y $7^3 + 7 = 350 \to 350 - 344 = 6$. ✓

---

## 3.7 Ejemplo completo 2: sumar dos puntos distintos, $G + 2G$

Ahora $P = G = (2, 12)$ y $Q = 2G = (7, 7)$. Son distintos, así que usamos la fórmula de
la recta.

**Paso 1:**

$$
m = \frac{7 - 12}{7 - 2} = \frac{-5}{5}
$$

El compañero de 5 en el reloj de 43 es **26** ($5 \cdot 26 = 130 = 3 \cdot 43 + 1$ ✓), así que

$$
m = -5 \cdot 26 = -130 \to -130 + 172 = \mathbf{42}
$$

(Tiene sentido: $\frac{-5}{5} = -1$, y $-1$ en el reloj de 43 es 42. El programa lo hace
en otro orden, primero $-5 \to 38$ y luego $38 \cdot 26 = 988 \to 42$, y da lo mismo: en el
reloj puedes dar vueltas cuando quieras.)

**Paso 2:**

$$
x_3 = 42^2 - 2 - 7 = 1764 - 9 = 1755 \to 1755 - 1720 = \mathbf{35}
$$

**Paso 3:**

$$
y_3 = 42 \cdot (2 - 35) - 12 = 42 \cdot (-33) - 12 = -1398 \to -1398 + 1419 = \mathbf{21}
$$

Resultado: $\;3G = G + 2G = (35, 21)$.

---

## 3.8 Sumar muchas veces: la clave privada y la pública

Repitiendo la receta: $1G = G$, $2G = G + G$, $3G = 2G + G$, $4G = 3G + G$, … El ejemplo
`03_curva_juguete` imprime todos:

```
 1G=( 2,12)    2G=( 7, 7)    3G=(35,21)    4G=(21,18)    5G=(12,12)    6G=(29,31)
 7G=(25,18)    8G=(32,40)    9G=(20,40)   10G=(42, 7)   11G=(40,25)   12G=(37,36)
13G=(13,21)   14G=(34,40)   15G=(38,21)   16G=(38,22)   17G=(34, 3)   18G=(13,22)
19G=(37, 7)   20G=(40,18)   21G=(42,36)   22G=(20, 3)   23G=(32, 3)   24G=(25,25)
25G=(29,12)   26G=(12,31)   27G=(21,25)   28G=(35,22)   29G=( 7,36)   30G=( 2,31)
31G=   O
```

Dos cosas que observar:

- Después de 31 pasos llegamos a $\mathcal{O}$ y la tabla vuelve a empezar: $32G = G$.
  Fíjate en que $30G = (2, 31)$ es la **pareja** de $G = (2, 12)$, porque $12 + 31 = 43$.
  Por eso $30G + G = \mathcal{O}$.
- Los puntos saltan por todas partes, sin ningún orden visible.

### Así funcionan las claves de Bitcoin

- **Clave privada** = un número $k$: cuántas veces se suma $G$.
- **Clave pública** = el punto al que se llega: $K = k \cdot G$.

Ejemplo de juguete: clave privada $k = 13$ → clave pública $K = (13, 21)$.

**Ir hacia adelante ($k \to K$) es fácil.** Se aplica la receta.

**Ir hacia atrás ($K \to k$) es difícil.** Si te doy $(13, 21)$ y te pregunto cuántas
veces se sumó $G$, no hay ninguna fórmula: tienes que ir calculando $G, 2G, 3G, \dots$
hasta que salga $(13, 21)$. A esto se le llama el **problema del logaritmo discreto**
(capítulo 4).

Con 31 puntos se resuelve en un instante. En Bitcoin el reloj tiene 78 cifras y hay
$\approx 2^{256}$ puntos, así que ir hacia atrás es imposible. Ir hacia adelante, en cambio,
sigue siendo rápido gracias al truco siguiente.

---

## 3.9 El truco para ir rápido hacia adelante: doblar y sumar

Para calcular $13G$ no hace falta sumar $G$ trece veces. Como $13 = 8 + 4 + 1$:

```
G                 (ya lo tenemos)
2G = G + G        doblar        → ( 7, 7)
4G = 2G + 2G      doblar        → (21,18)
8G = 4G + 4G      doblar        → (32,40)
12G = 8G + 4G     sumar         → (37,36)
13G = 12G + G     sumar         → (13,21)  ✓ igual que en la tabla
```

Son **5 operaciones en vez de 12**. Con una clave de 256 bits son unas 500 operaciones en
lugar de $2^{256}$. Es el mismo truco de "elevar al cuadrado" de Fermat (cap. 2.5) y de RSA:
allí se multiplicaba, aquí se suma.

> **La asimetría de toda la criptografía de Bitcoin:**
> hacia adelante, unas 500 operaciones; hacia atrás, unas $2^{128}$ con el mejor
> algoritmo conocido.

---

## 3.10 Cómo se ve en el código

| Idea | Juguete (números pequeños) | Bitcoin (256 bits) |
|---|---|---|
| reloj y compañeros | `md`, `inv` en `examples/03_curva_juguete.rs` | `src/field.rs` (`Fe`, `inv`) |
| la receta de sumar | `add` en `examples/03_curva_juguete.rs` | `add` en `src/point.rs` |
| doblar y sumar | (sumamos uno por uno) | `mul` en `src/point.rs` |
| el punto $G$ | $(2, 12)$ en el reloj de 43 | `g()` en `src/point.rs` (dos números de 78 cifras) |

Lee primero `add` del ejemplo (unas 15 líneas) y después la de `src/point.rs`: es la
misma receta, línea por línea.

---

## 3.11 Resumen

1. Un **punto** es un par $(x, y)$ del reloj que cumple $y^2 = x^3 + 7$.
2. Los puntos vienen en **parejas** $(x, y)$ y $(x, -y)$.
3. Hay un punto especial $\mathcal{O}$ que hace de cero.
4. **Sumar** puntos es una receta de 3 pasos, y el primero tiene una **división** (compañero).
5. **Clave privada** $k$ = cuántas veces sumas $G$. **Clave pública** $K = kG$ = dónde llegas.
6. Hacia adelante es rápido (doblar y sumar). Hacia atrás no hay atajo: hay que buscar.

---

## 3.12 Ejercicios (soluciones al final)

1. En el reloj de 13, comprueba que $(11, 8)$ está en la curva.
2. En el reloj de 43, ¿está $(35, 21)$ en la curva? Calcula los dos lados.
3. Calcula $4G = 2G + 2G$ con la receta de doblar, partiendo de $2G = (7, 7)$.
   Pista: necesitas el compañero de 14 en el reloj de 43.
4. Usando la tabla, ¿cuál es la clave pública si la clave privada es $k = 5$?
   ¿Y cuál es la clave privada si la clave pública es $(38, 22)$?
5. ¿Qué operaciones (doblar o sumar) usarías para calcular $10G$ rápido? (Pista: $10 = 8 + 2$.)

---

## Soluciones

1. $8^2 = 64 = 4 \cdot 13 + 12 \to 12$. $\;11^3 + 7 = 1338 = 102 \cdot 13 + 12 \to 12$. Son iguales ✓.
2. $21^2 = 441 = 10 \cdot 43 + 11 \to 11$. $\;35^3 + 7 = 42882 = 997 \cdot 43 + 11 \to 11$. **Sí** ✓.
3. Con $x_1 = 7$, $y_1 = 7$:
   - $m = \dfrac{3 \cdot 7^2}{2 \cdot 7} = \dfrac{147}{14}$. Primero $147 \to 147 - 129 = 18$.
     El compañero de 14 es **40** ($14 \cdot 40 = 560 = 13 \cdot 43 + 1$ ✓).
     $m = 18 \cdot 40 = 720 \to 720 - 688 = \mathbf{32}$.
   - $x_3 = 32^2 - 7 - 7 = 1024 - 14 = 1010 \to 1010 - 989 = \mathbf{21}$.
   - $y_3 = 32 \cdot (7 - 21) - 7 = -448 - 7 = -455 \to -455 + 473 = \mathbf{18}$.
   - $4G = (21, 18)$, igual que en la tabla ✓.
4. $5G = (12, 12)$. Y $(38, 22)$ es $16G$, así que la clave privada es **16**.
   (Para encontrarlo tuviste que *buscar* en la tabla: eso es el logaritmo discreto.)
5. $G \to 2G \to 4G \to 8G$ doblando (3 operaciones), y luego $8G + 2G = 10G$ (1 suma).
   Total: **4 operaciones** en vez de 9.

## Para profundizar

- **Andrea Corbellini**, *Elliptic Curve Cryptography: a gentle introduction*, partes 1 y 2:
  los dibujos de la recta y la tangente, y de dónde salen las fórmulas.
- **Christof Paar**, *Introduction to Cryptography*, clase sobre curvas elípticas (YouTube):
  hace en la pizarra justo estas cuentas en un reloj pequeño.
- **Jimmy Song**, *Programming Bitcoin*, caps. 2 y 3: lo mismo en Python, con ejercicios.
- **Computerphile**, "Elliptic Curves" (YouTube, 8 min): la intuición visual.
