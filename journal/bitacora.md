# Bitácora

Notas personales del viaje, una entrada por sesión: qué aprendí, qué no entendí y qué probar
después.

---

## 2026-12-08 — Arranque

**Hecho**

- Resolví el puzzle #14 desde cero (clave `0x2930`): primero en Python a 82 k claves/s,
  luego en Rust a 4,2 M claves/s por hilo y 72 M claves/s con 24 hilos.
- Implementé $\mathbb{F}_p$, la suma de puntos, las direcciones y el `Walker` con inversión por
  lotes. Los tests pasan contra k256 y contra la pubkey publicada del #14.
- Medí el escalado: fuerza bruta $\times 2$ por bit y BSGS $\times\sqrt 2$ por bit.
- La lotería del #71 queda como servicio al arrancar el PC.

**Lo que entendí**

- Entropía = $\log_2$ del número de posibilidades; cada bit duplica el trabajo.
- El #71 es seguro porque la dirección es un *hash*: sin la pubkey solo queda la fuerza bruta.
- Con la pubkey se puede hacer un encuentro a mitad de camino ($\sqrt W$), y por eso gastar
  el premio es peligroso.

**Dudas / pendiente**

- [ ] ¿Por qué exactamente $\Omega(\sqrt N)$ es el límite para grupos genéricos? (Shoup 1997)
- [ ] Implementar el canguro de Pollard.
- [ ] ¿Cuánto da la simetría $\pm$ en el Walker?
- [ ] Leer Corbellini parte 3 y 4.

## 2026-12-10: paralelismo en Haskell

**Lo que hice**

- `parMap rpar fib` en `~/code/haskell/parallel`, midiendo con `+RTS -N1` vs `-N12 -s`.
- Arreglé el `cannot find -lgmp` instalando `libgmp-dev`.

**Lo que entendí**

- Mismo resultado en paralelo es lo correcto: el paralelismo solo cambia el tiempo.
- `SPARKS: 0` = no corrió nada en paralelo. Comparar el *mismo* programa con `-N1` y `-N12`.
- Con `Integer`: 4,2 GB de basura y el GC frenando a los 12 núcleos → más lento.
- Con `Int` y 24 tareas iguales: cálculo 6,7× más rápido (0,128 s → 0,019 s).
- Medir con el binario (`$(cabal list-bin ...)`), no con `cabal run`.

**Dudas / pendiente**

- [x] Repetir con `fib 38`: **8,1×** con 12 núcleos (2,270 s → 0,280 s). Falta el 12× por el turbo y las 2 rondas.
- [x] `parMap rpar` crea 2 chispas por tarea; `parMap rseq` crea 1.
- [ ] Probar `parListChunk` con tareas diminutas.
- [ ] Probar ThreadScope (`+RTS -l`).
