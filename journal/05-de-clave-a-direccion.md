# 5. De clave a dirección: hashes y huellas

> **Objetivo del capítulo:** seguir el camino completo desde la clave privada hasta la
> dirección "1…" que ves en Bitcoin, y entender qué de ese camino se puede deshacer y qué
> no. Eso explica por qué el puzzle #71 es tan difícil.
>
> Ejemplo para ejecutar: `cargo run --release --example 05_direccion`

---

## 5.1 El camino completo

Una dirección de Bitcoin no es la clave pública: es el resultado de pasarla por una
cadena de transformaciones. Con la clave del puzzle #14 ($k = \texttt{0x2930}$):

```
1. clave privada k        = 0x2930   (un número)
2. clave pública K = k·G             (un punto de la curva)
3. comprimida: 02 o 03, luego x      (33 bytes)
4. SHA-256                           (32 bytes)
5. RIPEMD-160  ← "hash160"           (20 bytes)
6. ponerle delante un 00             (21 bytes)
7. añadir un checksum                (25 bytes)
8. escribir en Base58          →  1ErZWg5cFCe4Vw5BzgfzB74VNLaXEiEkhk
```

Vamos paso por paso. El ejemplo `05_direccion` imprime todos los bytes intermedios.

---

## 5.2 Pasos 1 y 2: la clave pública (ya lo sabes)

Del capítulo 3: la clave privada $k$ es un número, y la pública es el punto $K = k \cdot G$.
Para $k = \texttt{0x2930}$:

```
x = b4f1de58b8b41afe9fd4e5ffbdafaeab86c5db4769c15d6e6011ae7351e54759
y = 7875ee3c7e4d1b5c753d3747c7d5774b583da4d075fb8caf8cab311b0f350483
```

Un punto son **dos** números de 32 bytes: 64 bytes en total.

---

## 5.3 Paso 3: la compresión (de 64 bytes a 33)

Aquí se usa un truco del capítulo 3: los puntos vienen en **parejas** $(x, y)$ y $(x, -y)$.
Para cada $x$ hay solo dos $y$ posibles, y una es par y la otra impar.

Así que no hace falta guardar la $y$ entera: basta con **$x$ y un bit que diga si $y$ es par
o impar**. Ese bit se pone como primer byte:

- `02` si $y$ es par,
- `03` si $y$ es impar.

Para el #14, $y$ es impar, así que la clave pública comprimida es:

```
03 b4f1de58...e54759     (1 byte de prefijo + 32 de x = 33 bytes)
```

Quien reciba esto puede recuperar la $y$ resolviendo $y^2 = x^3 + 7$ y eligiendo la raíz
par o impar según el prefijo. Se pasó de 64 bytes a 33.

---

## 5.4 Pasos 4 y 5: los hashes (el corazón del capítulo)

Aquí está la pieza clave para entender el puzzle. Un **hash** es una función que toma datos
de cualquier tamaño y devuelve una "huella digital" de tamaño fijo. Tres propiedades:

1. **Determinista:** la misma entrada da siempre la misma huella.
2. **De un solo sentido:** de la huella **no se puede** recuperar la entrada. No hay cuentas
   que deshagan un hash; lo único posible es probar entradas hasta dar con una que coincida.
3. **Sin estructura:** cambiar un bit de la entrada cambia la huella por completo. Dos
   entradas "parecidas" dan huellas sin ninguna relación.

Bitcoin aplica **dos** hashes seguidos a la clave pública comprimida:

```
4.  SHA-256(clave comprimida)   = 7334d1e5...9d4bd2e5   (32 bytes)
5.  RIPEMD-160(ese resultado)   = 97f9281a...a4a4f655   (20 bytes)
```

A ese doble hash se le llama **hash160** (porque el resultado tiene 160 bits = 20 bytes).

### La analogía de la huella dactilar

Es como la huella de un dedo:

- Del dedo sale siempre la misma huella (determinista).
- De la huella **no puedes reconstruir el dedo** (un solo sentido).
- Dedos parecidos (gemelos) dan huellas distintas (sin estructura).

**Esto es lo que vuelve imposible el #71.** La dirección es la *huella* de la clave pública.
Aunque tuvieras la huella, no puedes recuperar la clave pública, y sin la clave pública no
puedes usar el truco de la raíz cuadrada del capítulo 4. Solo te queda la fuerza bruta.

---

## 5.5 Pasos 6, 7 y 8: empaquetar para humanos

Los últimos pasos no tienen que ver con seguridad, solo con que la dirección sea cómoda de
copiar y a prueba de erratas.

**Paso 6 — byte de versión.** Se pone un `00` delante. Ese `00` identifica que es una
dirección normal de la red principal (por eso todas empiezan por `1`).

**Paso 7 — checksum.** Se calcula SHA-256 dos veces de lo anterior y se toman los primeros 4
bytes. Se pegan al final. Sirven de "dígito de control": si copias mal un carácter, el
checksum no cuadra y la cartera avisa en vez de mandar el dinero al vacío.

```
6. 00 97f9281a...a4a4f655              (versión + hash160)
7. checksum = 468715ff                 (4 bytes de control)
```

**Paso 8 — Base58.** El número grande que forman esos 25 bytes se escribe en **base 58**:
un alfabeto de 58 símbolos que **quita los que se confunden** (`0`, `O`, `I`, `l`). Por eso
las direcciones no tienen esos caracteres.

```
8. 1ErZWg5cFCe4Vw5BzgfzB74VNLaXEiEkhk
```

---

## 5.6 Qué se puede deshacer y qué no

Esta es la idea para quedarse:

```
k  ──►  K  ──►  comprimida  ──►  SHA256  ──►  hash160  ──►  dirección
   fácil    fácil           ╲              ╲            reversible
                             ╲ UN SOLO      ╲ UN SOLO     (Base58)
                              SENTIDO         SENTIDO
```

- De la **dirección** se puede volver hasta el **hash160**: Base58 y el checksum son
  reversibles. Tu código lo hace en `h160_from_address`.
- Del **hash160** hacia atrás, **nada**. Ni al SHA-256, ni a la clave pública, ni a la
  privada. Los hashes son un muro de un solo sentido.

Por eso la lotería compara en el nivel del hash160:

```
para cada k:   hash160(comprimir(k·G))  ==  97f9281a…a4a4f655 ?
```

No intenta "deshacer" nada: genera candidatos hacia adelante y compara las huellas.

### Un apunte sobre computación cuántica

Quizá oíste que una computadora cuántica rompería Bitcoin. Con el **algoritmo de Shor**
podría ir de la clave pública $K$ a la privada $k$... **pero necesita $K$**. Para el #71,
que solo publica la *huella*, Shor no tiene por dónde empezar. Haría falta además romper los
hashes, un problema distinto donde lo cuántico solo ayuda a medias (algoritmo de Grover,
que apenas reduce a la raíz cuadrada). El #71 es sorprendentemente resistente, incluso
frente a lo cuántico, **justo porque esconde la clave pública tras un hash**.

---

## 5.7 Resumen

1. La dirección es el final de una cadena: clave privada → pública → comprimir → SHA-256 →
   RIPEMD-160 (hash160) → versión + checksum → Base58.
2. **Comprimir** aprovecha que los puntos van en parejas: guarda $x$ y un bit de paridad.
3. Un **hash** es una huella: determinista, de un solo sentido y sin estructura.
4. La dirección solo revela el **hash160**, no la clave pública.
5. Sin clave pública no hay raíz cuadrada (cap. 4): el #71 obliga a fuerza bruta, y hasta
   resiste a Shor.

---

## 5.8 Ejercicios (soluciones al final)

1. La clave pública comprimida del #14 empieza por `03`. ¿Es la $y$ par o impar?
2. ¿Por qué una dirección de Bitcoin nunca tiene el carácter `0` ni la letra `O`?
3. Si cambias un solo bit de la clave privada, ¿cómo cambia la dirección: un poco o del todo? ¿Por qué?
4. Tienes la dirección de un puzzle. ¿Puedes calcular su hash160? ¿Puedes calcular su clave pública? ¿Por qué una sí y otra no?
5. Ejecuta `cargo run --release --example 05_direccion -- 1`. ¿Qué dirección sale? ¿De qué puzzle es?

---

## Soluciones

1. **Impar.** `02` = par, `03` = impar.
2. Porque Base58 **quita** los símbolos que se confunden visualmente (`0`, `O`, `I`, `l`),
   para evitar erratas al copiar.
3. **Del todo.** Cambiar la clave da un punto $K$ completamente distinto, y la propiedad "sin
   estructura" del hash hace que la huella no tenga ninguna relación con la anterior.
4. El **hash160 sí** (deshaciendo Base58 y el checksum). La **clave pública no**: está detrás
   del muro de un solo sentido del hash. Por eso el #71 es tan difícil.
5. `1BgGZ9tcN4rm9KBzDn7KprQz87SZ26SAMH`, la dirección del **puzzle #1** (clave $k = 1$).

## Para profundizar

- **Jimmy Song**, *Programming Bitcoin*, cap. 4 (serialización y direcciones): hace esta
  cadena en Python, byte a byte.
- ***Mastering Bitcoin*** de Andreas Antonopoulos, cap. 4 (claves y direcciones), gratis en GitHub.
- El código: `src/address.rs` (compresión, hash160, Base58Check) y `examples/05_direccion.rs`.
