# btc-puzzle

Un diario para aprender criptografía de curvas elípticas rompiendo (o intentando romper)
el **Bitcoin puzzle de 2015**, con todo escrito desde cero en Rust: el cuerpo finito, la curva
secp256k1, las direcciones y una "lotería" que busca la clave del puzzle **#71**.

> Spoiler honesto: con este PC (≈ 72 M claves/s) recorrer el rango del #71 llevaría
> ~520 000 años.  La lotería es real, pero las probabilidades son de ~1 en 500 000 por año
> con el PC encendido 24/7.
> El valor está en entender *por qué*.  Ver [capítulo 6](journal/06-la-loteria.md).

## El diario

| # | Capítulo | Ejemplo para ejecutar |
|---|---|---|
| 0 | [Mapa del viaje](journal/00-mapa.md) | |
| 1 | [Entropía: por qué cada bit duplica el trabajo](journal/01-entropia.md) | `01_entropia` |
| 2 | [El reloj: aritmética modular](journal/02-aritmetica-modular.md) | `02_modular` |
| 3 | [La curva: puntos en el reloj](journal/03-curvas-elipticas.md) | `03_curva_juguete` |
| 4 | [El logaritmo discreto: ir hacia atrás](journal/04-logaritmo-discreto.md) | `04_escalado` |
| 5 | [De clave a dirección: hashes y huellas](journal/05-de-clave-a-direccion.md) | `05_direccion` |
| 6 | [La lotería: motor, probabilidades y riesgos](journal/06-la-loteria.md) | `06_coste_por_clave` |
| 7 | [Paralelismo en la CPU: muchos hilos a la vez](journal/07-paralelismo-cpu.md) | `07_paralelismo` |
| 8 | [Paralelismo en Haskell: los tres enemigos](journal/08-paralelismo-haskell.md) | `~/code/haskell/parallel` |
| 9 | [La GPU: hilos, bloques y warps](journal/09-gpu-hilos-bloques.md) | `~/code/cuda` |
| — | [Bitácora personal](journal/bitacora.md) | |

Cada ejemplo se ejecuta con:

```bash
cargo run --release --example 03_curva_juguete
```

## Leerlo en Neovim

Los capítulos son Markdown con fórmulas en `$...$` (sintaxis LaTeX):

- **Dentro de Neovide** (render-markdown + `latex2text` de `python3-pylatexenc`): títulos,
  tablas y fórmulas en Unicode (aproximadas). `<leader>um` alterna el render.
- **Vista previa fiel en el navegador** (KaTeX, se actualiza mientras escribes):
  `:MarkdownPreview` o `<leader>mv`.
- **Exportar el capítulo abierto:** `:Exportar pdf|tex|html` o `<leader>me` (PDF). Sale en `build/`.
- **Exportar el diario entero:** `make html`, `make tex` o `make pdf`.
  Necesita `pandoc`. Para PDF también `typst` (`cargo install --locked typst-cli`).
- **GitHub** renderiza las fórmulas directamente.

## La lotería

```bash
cargo test --release                              # 7 tests: contra k256 y puzzles reales
cargo run --release --bin loteria -- --puzzle 14 --sequential   # resuelve el #14 en ms
cargo run --release --bin loteria -- --bench 20   # mide tu velocidad
./deploy/install.sh                               # instala el servicio que arranca con el PC
journalctl --user -u loteria -f                   # verla trabajar
systemctl --user stop loteria                     # pararla (disable para que no arranque)
```

Si algún día encuentra la clave:

1. la escribe en `~/btc-puzzle-ENCONTRADA-71.txt` (permisos 600, con `fsync`: sobrevive a un apagón);
2. muestra una notificación de Windows (sin la clave) y se para;
3. en cada arranque, mientras ese archivo exista, **no busca**: vuelve a avisarte y sale.

Para probar cómo se ve el aviso: `loteria --notify-test`.
**Lee la sección de front-running del capítulo 6 antes de tocar la clave.**

## Estructura

```
src/field.rs     F_p con p = 2^256 - 2^32 - 977 (4 limbs de 64 bits)
src/point.rs     suma de puntos, doblar-y-sumar
src/address.rs   compresión, hash160, Base58Check
src/walk.rs      claves consecutivas con inversión por lotes (Montgomery)
src/bin/loteria.rs
python/puzzle.py la primera versión (82 k claves/s), para comparar
examples/        los experimentos numéricos de cada capítulo
tests/           comparación con k256 y con los puzzles #1 y #14
deploy/          servicio systemd + arranque de WSL con Windows
```
