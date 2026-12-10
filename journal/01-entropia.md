# 1. Entropía: por qué cada bit duplica el trabajo

## Qué es

Si un secreto puede tomar $W$ valores, **todos igual de probables**, su entropía es

$$
H = \log_2 W \quad \text{bits.}
$$

Es "cuántas preguntas de sí/no necesitas en el mejor caso para adivinarlo". Una moneda tiene
1 bit; un dado, $\log_2 6 \approx 2{,}58$ bits; una clave de Bitcoin bien generada, $\approx 256$ bits.

Dos consecuencias que lo explican todo:

- **Sumar un bit duplica $W$**: $2^{H+1} = 2 \cdot 2^H$.
- **Adivinar sin información** cuesta en promedio $W/2$ intentos: si el secreto está en un
  sitio uniforme al azar, lo encuentras en promedio a la mitad del recorrido.

## La entropía del puzzle #n

La clave está en $[2^{n-1}, 2^n)$, un intervalo de $2^n - 2^{n-1} = 2^{n-1}$ números. Así que

$$
H_n = n - 1 \text{ bits}, \qquad \mathbb{E}[\text{intentos}] = \frac{2^{n-1}}{2} = 2^{n-2}.
$$

El creador nos regaló $256 - (n-1)$ bits: todos los ceros a la izquierda.

## Los números (medidos en este PC)

`cargo run --release --example 01_entropia`. Tiempo **promedio**, es decir, la mitad del rango:

| n | bits | claves | Python (1 hilo) | Rust (1 hilo) | Rust (24 hilos) | GPU ~ |
|---:|---:|---:|---:|---:|---:|---:|
| 14 | 13 | 8,2e3 | 50 ms | 1 ms | 57 µs | 819 ns |
| 30 | 29 | 5,4e8 | 55 min | 1,1 min | 3,7 s | 54 ms |
| 40 | 39 | 5,5e11 | 39 días | 18 h | 1,1 h | 55 s |
| 50 | 49 | 5,6e14 | 109 años | 2,1 años | 45 días | 16 h |
| 60 | 59 | 5,8e17 | 1,1e5 años | 2175 años | 127 años | 1,8 años |
| 66 | 65 | 3,7e19 | 7,1e6 años | 1,4e5 años | 8118 años | 117 años |
| **71** | 70 | 1,2e21 | 2,3e8 años | 4,5e6 años | **2,6e5 años** | **3741 años** |
| 80 | 79 | 6,0e23 | 1,2e11 años | 2,3e9 años | 1,3e8 años | 1,9e6 años |
| 128 | 127 | 1,7e38 | | | | 5,4e20 años |
| 256 | 255 | 5,8e76 | | | | 1,8e59 años |

La edad del universo es $1{,}4 \times 10^{10}$ años.

### Cómo leer la tabla

- Mira la columna de 24 hilos: de $n=30$ a $n=40$ (10 bits) se pasa de 3,7 s a 1,1 h, es decir
  $\times 1024 = 2^{10}$. De 40 a 50, otra vez $\times 1024$. **Es una exponencial pura**.
- Una máquina **1000 veces** más rápida (la GPU frente a Python) solo "compra"
  $\log_2 1000 \approx 10$ bits. Contra 70 bits de entropía, 10 bits de ventaja no alcanzan.
- Por eso el #66 (2024) y el #69 (2025) cayeron con granjas de GPUs y suerte, y el #71
  (5 bits más = $\times 32$) sigue en pie.

## La intuición que quiero quedarme

> La seguridad no está en que el algoritmo sea secreto o complicado. Está en que el
> **espacio de búsqueda** es exponencial en el número de bits, y la velocidad del hardware
> solo crece de forma lineal (o como mucho exponencial *lenta*, como la ley de Moore).

## Para jugar

- Cambia las velocidades en `examples/01_entropia.rs` por las de `loteria --bench`.
- ¿Cuántos bits ganarías con 1 millón de GPUs? ($\log_2 10^6 \approx 20$).
  ¿Alcanza para el #71? ¿Y para el #160?
