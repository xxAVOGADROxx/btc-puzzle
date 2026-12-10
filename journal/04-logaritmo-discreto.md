# 4. El logaritmo discreto: ir hacia atrás

> **Objetivo del capítulo:** entender por qué "ir hacia atrás" (de la clave pública a la
> privada) es difícil, y las dos formas de hacerlo: la fuerza bruta cuando solo tienes la
> dirección, y un truco de raíz cuadrada cuando tienes la clave pública. Al final sabrás
> por qué el #71 sigue sin resolver y por qué el #140 es distinto.
>
> Solo necesitas los capítulos 2 y 3. Ejemplo para ejecutar:
> `cargo run --release --example 04_escalado` (tarda ~1 minuto).

---

## 4.1 El problema, en una frase

En el capítulo 3 vimos:

- **Hacia adelante** (fácil): tienes $k$, calculas $K = k \cdot G$ con doblar y sumar.
- **Hacia atrás** (difícil): tienes $K$, y quieres saber qué $k$ lo produjo.

Ese "hacia atrás" tiene nombre: **problema del logaritmo discreto** (en inglés *ECDLP*,
por *Elliptic Curve Discrete Logarithm Problem*). Se llama "logaritmo" porque es como
preguntar "¿a qué exponente elevé algo?", pero en el mundo de los puntos: "¿cuántas veces
sumé $G$?".

> **Dado $K$ y $G$, encontrar el número $k$ tal que $K = k \cdot G$.**

El puzzle #n te dice además que $k$ está entre $2^{n-1}$ y $2^n$. Tu trabajo es encontrarlo.

---

## 4.2 Por qué no se puede "despejar"

En el colegio, si tienes $5 \cdot x = 35$, despejas: $x = 35 / 5 = 7$. ¿Por qué no se puede
hacer lo mismo con $K = k \cdot G$ y "dividir entre G"?

Porque **"multiplicar por G" no es una multiplicación normal**. Es "sumar el punto G un
número de veces", y esa operación **no tiene una operación inversa**. No existe "dividir un
punto entre G". Lo único que puedes hacer es ir probando: calcular $1G$, $2G$, $3G$… hasta
que salga $K$.

Mira la tabla de la curva de juguete del capítulo 3 (reloj de 43):

```
 1G=( 2,12)   2G=( 7, 7)   3G=(35,21)   4G=(21,18)   5G=(12,12)
 ...
13G=(13,21)  14G=(34,40)  15G=(38,21)  16G=(38,22)  ...
```

Si te doy $K = (38, 22)$ y te pregunto el $k$, no hay ninguna fórmula. Tienes que recorrer
la tabla hasta encontrarlo (es $16G$). Con 31 puntos se hace al instante. Con $2^{256}$
puntos, nunca.

---

## 4.3 Dos situaciones muy distintas

Aquí está el corazón del capítulo. **El trabajo que cuesta depende de qué información tienes.**

### Caso A: solo tienes la DIRECCIÓN (puzzles #71, #72, …)

Recuerda el capítulo 5 (lo leerás después, pero adelanto la idea): la dirección de Bitcoin
no es la clave pública $K$, sino un **hash** de $K$. Un hash es como una huella digital:
dado $K$ sale la huella, pero de la huella **no puedes recuperar $K$**, ni hacer cuentas
con ella.

Entonces lo único que puedes hacer es **fuerza bruta**:

```
para cada k = 2^70, 2^70 + 1, 2^70 + 2, …:
    calcula el punto k·G
    calcula su huella (hash)
    ¿es igual a la dirección del puzzle?
```

Si el rango tiene $W$ claves, en promedio pruebas $W/2$ antes de acertar. Esto es lo que
hace tu lotería. **Es caro: el trabajo es proporcional a $W$.**

### Caso B: tienes la CLAVE PÚBLICA $K$ (puzzles #135, #140, …)

En 2019, el creador del puzzle hizo una transacción que dejó la clave pública $K$ visible
para los puzzles #130, #135, #140, … (de cinco en cinco). Para esos, **sí tienes $K$**, y
$K$ es un punto con el que puedes hacer álgebra.

Eso cambia todo: hay un truco que encuentra $k$ en **raíz cuadrada** del trabajo:
$\sqrt{W}$ en vez de $W$. Lo vemos ahora.

---

## 4.4 El truco de la raíz cuadrada: paso a bebé, paso a gigante

En inglés se llama *baby-step giant-step* (BSGS). La idea es un **encuentro a mitad de
camino**, como cuando dos personas se buscan en una calle larga y en vez de que una recorra
toda la calle, cada una camina la mitad.

### La idea

Queremos $k$ en un rango de tamaño $W$. Elegimos un número $m \approx \sqrt{W}$ (la raíz
cuadrada). Todo número $k$ se puede escribir como:

$$
k = i \cdot m + j, \qquad \text{con } j \text{ entre } 0 \text{ y } m-1.
$$

Es como medir una distancia en "zancadas de tamaño $m$" ($i$ zancadas) más "pasitos"
($j$). Por ejemplo, con $m = 6$: el número $21 = 3 \cdot 6 + 3$, o sea 3 zancadas y 3 pasitos.

Ahora, $K = k \cdot G = (i \cdot m + j) \cdot G$. Reordenamos:

$$
K - i \cdot m \cdot G = j \cdot G.
$$

El lado derecho solo depende de $j$ (los pasitos). El izquierdo, de $i$ (las zancadas).
La estrategia:

1. **Pasos de bebé:** calcula todos los $j \cdot G$ posibles (hay solo $m$) y guárdalos en
   una tabla (una libreta donde buscas rápido).
2. **Pasos de gigante:** ve restando $m \cdot G$ a $K$ una y otra vez. Cada resta es "una
   zancada hacia atrás". En cada paso, mira si el resultado está en la tabla de bebés.
3. Cuando **coincide**, ya tienes $i$ (cuántas zancadas restaste) y $j$ (lo que encontraste
   en la tabla). Entonces $k = i \cdot m + j$.

Son $m$ pasos de bebé + como mucho $m$ pasos de gigante $= 2\sqrt{W}$, en vez de $W$.

### Ejemplo completo a mano (curva de juguete)

Usamos el reloj de 43, $G = (2, 12)$, que tiene 31 puntos. Supongamos que alguien escondió
la clave privada $k$ y solo nos dio la clave pública:

$$
K = (42, 36).
$$

Queremos encontrar $k$ sin mirar la tabla entera. Como hay 31 puntos,
$m = \lceil\sqrt{31}\rceil = 6$.

**Paso 1 — bebés: calcula $j \cdot G$ para $j = 0, 1, 2, 3, 4, 5$**

```
0·G = O  (el punto especial)
1·G = ( 2, 12)
2·G = ( 7,  7)
3·G = (35, 21)
4·G = (21, 18)
5·G = (12, 12)
```

Guárdalos en una libreta: "si veo (35,21), es j=3", etc.

**Paso 2 — gigantes: resta $6G$ a $K$ repetidamente**

Primero necesitamos $6G = (29, 31)$, y "restar $6G$" es sumar su pareja $-6G = (29, 12)$
(acuérdate: la pareja cambia el signo de la $y$, y $-31 \equiv 12$ en el reloj de 43).

```
i=0:  R = K        = (42, 36)   ¿está en la libreta de bebés? NO
i=1:  R = R - 6G   = (38, 21)   ¿está? NO
i=2:  R = R - 6G   = (20, 40)   ¿está? NO
i=3:  R = R - 6G   = (35, 21)   ¿está? ¡SÍ! → es j = 3
```

**Paso 3 — junta las piezas**

Encontramos la coincidencia en $i = 3$ zancadas, y era $j = 3$:

$$
k = i \cdot m + j = 3 \cdot 6 + 3 = 21.
$$

Comprobación: $21 \cdot G = (42, 36) = K$ ✓ (míralo en la tabla).

**Hicimos 6 bebés + 4 gigantes = 10 operaciones**, en lugar de recorrer hasta 21 puntos a
lo bruto. Con números pequeños la diferencia es poca; con números grandes es la diferencia
entre posible e imposible.

### El coste de la libreta

El truco tiene un precio: la tabla de bebés ocupa **memoria** proporcional a $\sqrt{W}$.
Para el #71 serían $\sqrt{2^{70}} = 2^{35}$ entradas, unos 34 mil millones: demasiado para
guardarlas. Por eso en la práctica se usa una variante que veremos en 4.6.

---

## 4.5 El experimento: ver crecer los dos costos

`cargo run --release --example 04_escalado` hace exactamente esto sobre la curva **real**
de Bitcoin: esconde una clave en $[2^{n-1}, 2^n)$ y la busca de las dos formas, para $n$
cada vez más grande. Un solo hilo, para poder comparar.

**Fuerza bruta** (solo la dirección), medido en tu PC:

| n | claves en el rango | probadas | tiempo |
|---:|---:|---:|---:|
| 20 | 5,2e5 | 1,6e5 | 0,04 s |
| 24 | 8,4e6 | 7,7e6 | 1,9 s |
| 28 | 1,3e8 | 1,8e7 | 4,4 s |
| 30 | 5,4e8 | 1,2e8 | 28 s |

Cada 2 bits, el tiempo se **multiplica por 4** ($\times 2$ por bit). Es la exponencial del
capítulo 1.

**BSGS** (con la clave pública):

| n | claves en el rango | operaciones | tabla (entradas) | tiempo |
|---:|---:|---:|---:|---:|
| 24 | 8,4e6 | 4,4e3 | 3,1e3 | 0,01 s |
| 32 | 2,1e9 | 7,1e4 | 4,7e4 | 0,11 s |
| 40 | 5,5e11 | 1,0e6 | 7,4e5 | 1,2 s |
| 44 | 8,8e12 | 5,8e6 | 3,0e6 | 12 s |

Cada 4 bits, las operaciones se multiplican por **4**, no por 16. Eso es la raíz cuadrada:
$\sqrt{2^4} = 2^2 = 4$. Fíjate en que con $n = 44$, BSGS tarda 12 s, mientras que la fuerza
bruta en ese mismo rango tardaría unos **12 días**.

**Extrapolación a los puzzles reales** (1 hilo de tu PC):

| puzzle | fuerza bruta (solo dirección) | con la clave pública (BSGS/canguro) |
|---:|---:|---:|
| #66 | 1,4e5 años | 7 horas |
| #71 | 4,6e6 años | 1,7 días |
| #135 | 8,4e25 años | 2,0e7 años |
| #160 | 2,8e33 años | 1,2e11 años |

**Esta tabla es la respuesta a "¿por qué nadie ha resuelto el #71?":**

- El #71 **solo publica la dirección**, así que está en la columna de la izquierda:
  millones de años en un PC, miles de años en una granja de GPUs.
- El #135 **sí tenía la clave pública**, así que estaba en la columna de la derecha, y por
  eso se pudo resolver en 2026 con suficientes GPUs.

---

## 4.6 El canguro de Pollard (lo que se usa de verdad)

BSGS tiene el problema de la libreta gigante. **El canguro de Pollard** (en inglés
*Pollard's kangaroo* o *lambda*) consigue el mismo $\sqrt{W}$ pero usando **casi nada de
memoria**. Es lo que usó quien resolvió el #135.

La idea, en intuición:

- Imagina dos canguros saltando por una línea (las claves posibles). Los saltos no son al
  azar puro: el tamaño del salto depende de **dónde** está el canguro, con una regla fija.
  Así que dos canguros que pasen por el mismo punto, a partir de ahí **dan los mismos saltos**.
- Un canguro **domesticado** empieza en un punto conocido y va dejando marcas por donde pasa.
- Un canguro **salvaje** empieza en $K$ (la clave que buscamos).
- Cuando el salvaje cae en una marca del domesticado, sabemos que a partir de ahí harían el
  mismo camino: **han chocado**. Como los dos llevaban la cuenta de cuánto saltaron,
  restando las dos cuentas sale $k$.

Es como rastrear a dos personas por sus huellas en la arena: cuando una huella pisa otra,
sabes que sus caminos se cruzaron. Usa memoria $O(1)$ (solo guarda unas pocas marcas) y se
reparte muy bien entre miles de GPUs, por eso es el método real para los puzzles con clave
pública.

---

## 4.7 ¿No hay nada mejor que la raíz cuadrada?

Para un grupo "genérico", **no**. Hay un teorema (Shoup, 1997) que demuestra que cualquier
método que solo use las operaciones del grupo (sumar puntos) necesita al menos $\sqrt{N}$
pasos. secp256k1 no tiene ninguna estructura conocida que se pueda aprovechar para hacerlo
mejor.

Con $N \approx 2^{256}$, eso da $\sqrt{2^{256}} = 2^{128}$ operaciones para romper una clave
normal de Bitcoin, aunque tengas la clave pública. $2^{128}$ es inalcanzable para siempre
con computación clásica. Esa es la famosa **"seguridad de 128 bits"** de Bitcoin.

> Comparación con RSA: para factorizar $n = pq$ **sí** existe algo mejor que la fuerza
> bruta (la criba de cuerpos de números, subexponencial). Por eso RSA necesita 3072 bits
> para igualar la seguridad de una curva de 256 bits. Es la razón por la que Bitcoin eligió
> curvas. (Y es justo lo que una IA o un matemático tendría que descubrir para curvas,
> como hablamos: un atajo que hoy nadie conoce.)

---

## 4.8 Resumen

1. **Logaritmo discreto:** dado $K$, encontrar $k$ con $K = k \cdot G$. Es el "hacia atrás".
2. No se puede despejar porque "multiplicar por G" no tiene inversa: hay que **buscar**.
3. **Solo con la dirección** (hash): fuerza bruta, trabajo $\propto W$. Es el caso del #71.
4. **Con la clave pública**: BSGS o canguro, trabajo $\propto \sqrt{W}$. Es el caso del #135, #140.
5. La raíz cuadrada es lo mejor posible para un grupo genérico (teorema de Shoup).
6. Por eso el #71 resiste y el #135 cayó: no es por el tamaño, es por **qué información se publicó**.

---

## 4.9 Ejercicios (soluciones al final)

1. En el reloj de 43, usa BSGS para encontrar $k$ si $K = (40, 25)$. Usa $m = 6$ y la tabla
   de bebés de 4.4. (Pista: ve restando $6G = (29,31)$, es decir sumando $(29, 12)$.)
2. Si un puzzle tiene $2^{40}$ claves y tu PC prueba $4 \cdot 10^6$ por segundo por fuerza
   bruta, ¿cuánto tardas en promedio? ¿Y con BSGS a $10^6$ operaciones por segundo?
3. El #71 tiene 70 bits de rango. ¿Cuántas operaciones necesita el canguro, más o menos?
   (Pista: $\sqrt{2^{70}}$.) ¿Y cuántas la fuerza bruta?
4. ¿Por qué gastar los fondos del #71 es peligroso, pero gastar los del #140 no? (Piensa en
   qué se hace público al gastar y en qué columna de la tabla de 4.5 cae cada uno.)

---

## Soluciones

1. Bebés igual que antes. Gigantes restando $6G$:
   $i=0$: $(40,25)$ no; $i=1$: $(42,7)$... seguir hasta dar con uno de la libreta.
   Al final sale $k = 11$ (porque $11 = 1\cdot 6 + 5$, y $5G = (12,12)$ aparece tras una
   zancada). Comprueba: $11G = (40, 25)$ ✓ en la tabla del capítulo 3.
2. Fuerza bruta: $2^{40}/2 \div (4\cdot10^6) \approx 1{,}4 \times 10^5$ s $\approx$ **1,5 días**.
   BSGS: $2\sqrt{2^{40}} = 2 \cdot 2^{20} \approx 2\times10^6$ operaciones $\div 10^6 \approx$ **2 segundos**.
3. Canguro: $\sqrt{2^{70}} = 2^{35} \approx 3,4\times10^{10}$ operaciones (horas/días en GPU).
   Fuerza bruta: $2^{69} \approx 5,9\times10^{20}$ (millones de años). La diferencia es brutal.
4. Al **gastar** se publica la clave pública $K$. El #71 pasa de la columna izquierda
   (millones de años) a la derecha (días): un bot te roba el premio antes de que confirme.
   El #140 ya tenía $K$ pública desde 2019, así que gastarlo no revela nada nuevo.

## Para profundizar

- **Andrea Corbellini**, *Elliptic Curve Cryptography: breaking security* (parte 4): BSGS,
  Pollard rho y canguro con dibujos.
- **Christof Paar**, *Understanding Cryptography*, cap. 8 (logaritmo discreto y ataques).
- **Galbraith**, *Mathematics of Public Key Cryptography*, cap. 14: el canguro con rigor.
- El código: `examples/04_escalado.rs` (la tabla de arriba) y `src/bin/loteria.rs::scan`
  (la fuerza bruta con el truco del capítulo 6).
