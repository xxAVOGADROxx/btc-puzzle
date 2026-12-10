# 2. El reloj: aritmética modular

> **Objetivo del capítulo:** entender qué significa "mod 17", cómo se suma, resta,
> multiplica y, sobre todo, **cómo se divide** en ese mundo. Al final sabrás leer la
> tabla de "compañeros" (inversos) y por qué Bitcoin la necesita.
>
> Ejemplo para ejecutar: `cargo run --release --example 02_modular`

---

## 2.1 Un reloj de 17 horas

Imagina un reloj con **17 horas**, numeradas del 0 al 16, en lugar de 12.
Cuando pasas del 16, vuelves al 0.

```
            0
       16       1
    15             2
  14                 3
  13                 4
    12             5
       11       6
         10  9  8  7
```

En este mundo **solo existen los números del 0 al 16**. A este mundo lo llamamos
**"módulo 17"** o, en notación matemática, $\mathbb{F}_{17}$ (la F es de *field*,
"cuerpo"; no te preocupes por el nombre).

Cualquier número "de fuera" se mete en el reloj **dando vueltas**. Dar vueltas es quedarse
con el **resto** de dividir entre 17.

### Cómo calcular el resto a mano

Para saber dónde cae el 70 en el reloj de 17:

1. ¿Cuántas veces cabe 17 en 70? $17 \cdot 4 = 68$, y $17 \cdot 5 = 85$ ya se pasa. Cabe **4** veces.
2. Lo que sobra: $70 - 68 = 2$.

El 70 cae en el **2**. Se escribe:

$$
70 \equiv 2 \pmod{17}
$$

El símbolo $\equiv$ se lee "**es lo mismo que, en el reloj**". "mod 17" dice qué reloj usamos.

Más ejemplos:

| número | cuántas veces cabe 17 | sobra | en el reloj |
|---:|---|---:|---:|
| 19 | $1$ ($17$) | $19 - 17$ | **2** |
| 35 | $2$ ($34$) | $35 - 34$ | **1** |
| 100 | $5$ ($85$) | $100 - 85$ | **15** |
| 17 | $1$ ($17$) | $17 - 17$ | **0** |

---

## 2.2 Sumar, restar y multiplicar

**Sumar** = avanzar en el reloj.

$$
5 + 14 = 19 \equiv 2 \pmod{17}
$$

Desde las 5 avanzas 14 horas: das una vuelta completa y caes en el 2.

**Restar** = retroceder en el reloj.

$$
3 - 9 = -6 \equiv 11 \pmod{17}
$$

Desde las 3 retrocedes 9: 2, 1, 0, 16, 15, 14, 13, 12, **11**.
(Truco: si sale negativo, súmale 17 hasta que sea positivo: $-6 + 17 = 11$.)

**Multiplicar** = multiplicar normal y luego meterlo en el reloj.

$$
5 \cdot 14 = 70 \equiv 2 \pmod{17}
$$

Hasta aquí, todo es igual que con números normales; solo hay que acordarse de
"dar vueltas" al final.

---

## 2.3 El problema: ¿cómo se divide?

Con números normales, dividir entre 5 es multiplicar por $\frac{1}{5}$, porque

$$
5 \cdot \tfrac{1}{5} = 1 .
$$

Pero **en el reloj no hay fracciones**: $\frac{1}{5} = 0{,}2$ no es ninguna hora del reloj.
Así que hacemos otra pregunta:

> ¿Hay algún número $x$ **del reloj** tal que $5 \cdot x$ caiga en el **1**?

Si existe, ese $x$ hace el papel de $\frac15$. Lo llamamos el **compañero** de 5
(los matemáticos lo llaman **inverso** y lo escriben $5^{-1}$).

### Buscarlo probando

Probamos $x = 1, 2, 3, \dots$ hasta que $5 \cdot x$ caiga en el 1:

| $x$ | $5 \cdot x$ | en el reloj de 17 |
|---:|---:|---:|
| 1 | 5 | 5 |
| 2 | 10 | 10 |
| 3 | 15 | 15 |
| 4 | 20 | 3 |
| 5 | 25 | 8 |
| 6 | 30 | 13 |
| **7** | **35** | **1** ✓ |

El compañero de 5 es **7**: $\;5^{-1} = 7$.

### La tabla de compañeros

Haciendo lo mismo con todos los números se obtiene esta tabla:

```
a    |  1  2  3  4  5  6  7  8  9 10 11 12 13 14 15 16
a⁻¹  |  1  9  6 13  7  3  5 15  2 12 14 10  4 11  8 16
```

- **`a`** es simplemente *cualquier número del reloj* (del 1 al 16).
- **`a⁻¹`** es *su compañero*: el número que, multiplicado por `a`, cae en el 1.
- Se lee **por columnas**. La columna del 5 dice: "el compañero de 5 es 7".

Comprobemos algunas columnas:

| `a` | `a⁻¹` | $a \cdot a^{-1}$ | en el reloj |
|---:|---:|---:|---:|
| 2 | 9 | 18 | 1 ✓ |
| 3 | 6 | 18 | 1 ✓ |
| 4 | 13 | 52 | 1 ✓ ($52 - 51$) |
| 16 | 16 | 256 | 1 ✓ ($256 - 255$) |

Fíjate en que los compañeros van en parejas: el compañero de 5 es 7 **y** el de 7 es 5.

### Dividir = multiplicar por el compañero

Esta es **la idea más importante del capítulo**:

> En el reloj, **dividir entre $a$** es **multiplicar por el compañero de $a$**.

Ejemplo: $\;3 / 5\;$ en el reloj de 17.

$$
\frac{3}{5} = 3 \cdot 5^{-1} = 3 \cdot 7 = 21 \equiv 4 \pmod{17}
$$

¿Es correcto? Si $\frac35 = 4$, entonces $4 \cdot 5$ debería ser 3:

$$
4 \cdot 5 = 20 \equiv 3 \pmod{17} \quad ✓
$$

Otro: $\;10 / 3 = 10 \cdot 3^{-1} = 10 \cdot 6 = 60 \equiv 9$. Comprobación: $9 \cdot 3 = 27 \equiv 10$ ✓.

**¿Para qué lo queremos?** En el capítulo 3, para sumar puntos de la curva hay que
calcular una pendiente $m = \dfrac{y_2 - y_1}{x_2 - x_1}$: **una división**.

---

## 2.4 ¿Por qué 17? ¿Por qué un número primo?

Probemos con un reloj de **15** horas (15 no es primo: $15 = 3 \cdot 5$) y busquemos el
compañero de 5:

```
x      |  1  2  3  4  5  6  7  8  9 10 11 12 13 14
5·x    |  5 10  0  5 10  0  5 10  0  5 10  0  5 10     ← nunca sale 1
```

**El 5 no tiene compañero** en el reloj de 15: solo salen 5, 10 y 0. Con el 3 pasa lo
mismo (salen 3, 6, 9, 12, 0). Pero el 7 sí lo tiene:

```
7·x    |  7 14  6 13  5 12  4 11  3 10  2  9  1  8     ← x = 13 da 1
```

La regla: un número tiene compañero **si no comparte ningún divisor con el tamaño del
reloj**. El 5 comparte el 5 con 15, y el 7 no comparte nada.

Con un **primo** como tamaño del reloj, ningún número (salvo el 0) comparte divisores con
él, así que **todos tienen compañero** y siempre se puede dividir. Por eso Bitcoin
usa un reloj de tamaño primo.

> Esto te suena de RSA: allí $e$ tenía que no compartir divisores con $\varphi(n)$,
> justamente para que existiera su compañero $d$.

---

## 2.5 El atajo: Fermat

Probar uno por uno funciona con 17. Pero el reloj de Bitcoin tiene

$$
p = 115792089237316195423570985008687907853269984665640564039457584007908834671663
$$

horas (78 cifras). Probar uno por uno es imposible. Hace falta una **fórmula**.

El **pequeño teorema de Fermat** da una:

> Si $p$ es primo, el compañero de $a$ es **$a$ multiplicado por sí mismo $p-2$ veces**:
> $$a^{-1} = a^{p-2} \pmod p$$

Con $p = 17$: el compañero de 5 es $5^{15}$. Pero no hace falta multiplicar 15 veces.
Se usa el truco de **elevar al cuadrado** (el mismo de RSA):

```
5¹ = 5
5² = 25        ≡  8      (25 - 17)
5⁴ = 8·8 = 64  ≡ 13      (64 - 51)
5⁸ = 13·13 = 169 ≡ 16    (169 - 153)
```

Y como $15 = 8 + 4 + 2 + 1$:

$$
5^{15} = 5^8 \cdot 5^4 \cdot 5^2 \cdot 5^1 \equiv 16 \cdot 13 \cdot 8 \cdot 5
$$

Paso a paso: $16 \cdot 13 = 208 \equiv 4$, luego $4 \cdot 8 = 32 \equiv 15$, luego
$15 \cdot 5 = 75 \equiv 7$. Sale **7**, igual que probando. ✓

Con $p$ de 78 cifras son unas 256 elevaciones al cuadrado: el ordenador lo hace en 4 µs.
Es lo que hace `Fe::inv` en [src/field.rs](../src/field.rs).

**¿Por qué funciona Fermat?** No hace falta saberlo para seguir. Se puede usar como una
fórmula. Si te pica la curiosidad, la explicación está en Paar, *Understanding
Cryptography*, cap. 6, o en el vídeo de Khan Academy sobre el teorema de Fermat.

---

## 2.6 Resumen

1. **mod $p$** = un reloj de $p$ horas; los números "dan vueltas" (te quedas con el resto).
2. Sumar, restar y multiplicar funcionan como siempre, y al final das vueltas.
3. **No hay fracciones.** Dividir entre $a$ = multiplicar por su **compañero** $a^{-1}$,
   el número que cumple $a \cdot a^{-1} \equiv 1$.
4. Si $p$ es **primo**, todo número (menos el 0) tiene compañero.
5. El compañero se calcula con Fermat: $a^{-1} = a^{p-2}$, que es rápido incluso para
   números gigantes.

---

## 2.7 Ejercicios (soluciones al final)

1. ¿Dónde cae 50 en el reloj de 17?
2. Calcula $12 + 9$, $4 - 10$ y $6 \cdot 6$ en el reloj de 17.
3. Encuentra el compañero de 3 en el reloj de 17 **probando uno por uno**. Compáralo con la tabla.
4. Calcula $\;7 / 2\;$ en el reloj de 17 y comprueba el resultado.
5. En el reloj de 15, ¿tiene compañero el 4? ¿Y el 6? (Usa la regla de los divisores.)
6. Calcula $3^{15}$ en el reloj de 17 con el truco de elevar al cuadrado.
   ¿Coincide con el compañero de 3?

---

## 2.8 Para curiosos: el truco del primo de Bitcoin

*(Puedes saltarte esta sección; no hace falta para los capítulos siguientes.)*

El primo de Bitcoin tiene una forma especial:

$$
p = 2^{256} - C, \qquad C = 2^{32} + 977 .
$$

Esto significa que $2^{256} \equiv C$ en ese reloj, porque $2^{256}$ es "una vuelta más
$C$". Así, para meter en el reloj el resultado de una multiplicación grande no hace falta
dividir: se parte el número en "parte alta" $H$ y "parte baja" $L$, con
$t = H \cdot 2^{256} + L$, y se reemplaza $2^{256}$ por $C$:

$$
t \equiv H \cdot C + L .
$$

Miniatura con $p = 2^8 - 5 = 251$, donde $2^8 = 256 \equiv 5$:

```
200 · 177 = 35400 = 138·256 + 72
          ≡ 138·5 + 72 = 762
          = 2·256 + 250 ≡ 2·5 + 250 = 260
          ≡ 9   (mod 251)        comprobación directa: 35400 mod 251 = 9 ✓
```

Es lo que hace `impl Mul for Fe` en [src/field.rs](../src/field.rs).

### Otra manera de encontrar el compañero: Euclides extendido

Es el algoritmo que usaste en RSA para obtener $d$. Escribe $1$ como combinación de
$a$ y $p$: $\;s \cdot a + t \cdot p = 1$. Leído en el reloj, $p \equiv 0$, así que queda
$s \cdot a \equiv 1$, y $s$ es el compañero. Para $a = 5$, $p = 17$:
$7 \cdot 5 - 2 \cdot 17 = 35 - 34 = 1$, así que $5^{-1} = 7$.
El ejemplo `02_modular` imprime la tabla completa de pasos.

---

## Soluciones

1. $17 \cdot 2 = 34$, y $50 - 34 = $ **16**.
2. $12 + 9 = 21 \equiv$ **4**; $\;4 - 10 = -6 \equiv$ **11**; $\;6 \cdot 6 = 36 \equiv$ **2** ($36 - 34$).
3. $3 \cdot 1 = 3$, $3 \cdot 2 = 6$, $3 \cdot 3 = 9$, $3 \cdot 4 = 12$, $3 \cdot 5 = 15$,
   $3 \cdot 6 = 18 \equiv 1$ ✓. El compañero es **6**, igual que en la tabla.
4. $7 / 2 = 7 \cdot 2^{-1} = 7 \cdot 9 = 63 \equiv$ **12** ($63 - 51$).
   Comprobación: $12 \cdot 2 = 24 \equiv 7$ ✓.
5. El 4 **sí**: no comparte divisores con 15 ($4 \cdot 4 = 16 \equiv 1$, es su propio compañero).
   El 6 **no**: comparte el 3 con 15.
6. $3^2 = 9$, $\;3^4 = 81 \equiv 13$, $\;3^8 = 169 \equiv 16$.
   $3^{15} = 3^8 \cdot 3^4 \cdot 3^2 \cdot 3 \equiv 16 \cdot 13 \cdot 9 \cdot 3$:
   $16 \cdot 13 = 208 \equiv 4$, $\;4 \cdot 9 = 36 \equiv 2$, $\;2 \cdot 3 =$ **6** ✓.

## Para profundizar

- **Khan Academy**, *Criptografía → aritmética modular* (con el reloj; parte en español).
- **Píldoras Thoth** de Jorge Ramió (YouTube, en español): "¿Qué es el inverso multiplicativo?".
- **Christof Paar**, *Introduction to Cryptography*, clases 1 y 2 (YouTube) y el cap. 1 del libro.
- **Jimmy Song**, *Programming Bitcoin*, cap. 1: lo mismo en Python, con ejercicios.
