# 0. Mapa del viaje

## El puzzle

En enero de 2015 alguien envió bitcoins a 256 direcciones. La clave privada de la
dirección **#n** es un número escondido en el intervalo

$$
2^{n-1} \le k < 2^n .
$$

Quien encuentre la clave puede gastar lo que hay en esa dirección. Del #1 al #70 ya
están resueltos. También cayeron el #75, #80, …, #130 y el #135 (este último en julio
de 2026), que son los que tienen la clave pública expuesta. El primero sin resolver es
el **#71**, con unos 7,1 BTC.

## Las preguntas que vamos a responder

1. ¿Por qué el #14 se resuelve en milisegundos y el #71 en cientos de miles de años, si
   solo hay 57 bits de diferencia? → **entropía** (cap. 1)
2. ¿Qué es exactamente una clave pública de Bitcoin? → **aritmética modular** (cap. 2) y
   **curvas elípticas** (cap. 3)
3. ¿Por qué no se puede "despejar" k de K = k·G? → **el logaritmo discreto** (cap. 4)
4. ¿Por qué los puzzles con la clave pública expuesta caen *muchísimo* antes? → cap. 4
5. ¿Qué publica realmente el puzzle y qué no? → **hashes y direcciones** (cap. 5)
6. ¿Cómo se hace un buscador rápido, cuánto vale jugar y qué pasa si ganas? → cap. 6

## Puente desde RSA

| | RSA | Curvas elípticas (Bitcoin) |
|---|---|---|
| Objetos | enteros módulo $n = pq$ | puntos $(x,y)$ con $y^2 = x^3+7$ módulo $p$ |
| Operación | multiplicar | "sumar" puntos |
| Clave privada | $d$ | un número $k$ |
| Clave pública | $(n, e)$ | el punto $K = k \cdot G$ |
| Lo fácil | $m^e \bmod n$ | $k \cdot G$ (doblar y sumar) |
| Lo difícil | factorizar $n$ | dado $K$, hallar $k$ (logaritmo discreto) |
| Clave de 128 bits de seguridad | ~3072 bits | 256 bits |

La última fila explica por qué Bitcoin usa curvas: para factorizar existen algoritmos
*subexponenciales* (la criba de cuerpos de números). Para el logaritmo discreto en una buena
curva no se conoce nada mejor que $\sqrt{N}$.

## Lecturas

- Andrea Corbellini, *Elliptic Curve Cryptography: a gentle introduction* (4 posts).
- Jimmy Song, *Programming Bitcoin*, caps. 1–4 (gratis en GitHub).
- Hoffstein, Pipher, Silverman, *An Introduction to Mathematical Cryptography*, caps. 2 y 6.
- Galbraith, *Mathematics of Public Key Cryptography*, cap. 14 (rho, canguro).
