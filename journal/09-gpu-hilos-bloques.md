# 9. La GPU: hilos, bloques y warps

> **Objetivo del capítulo:** entender qué es un "hilo" en la CPU, en Haskell y en la GPU
> (no son lo mismo), cómo organiza CUDA sus hilos en bloques y warps, y cómo saber los
> límites de tu propia tarjeta para elegir bien cuántos lanzar.
>
> Carpeta de pruebas: `~/code/cuda` (con `Makefile` y `compile_flags.txt`).

---

## 9.1 Tres cosas que se llaman "paralelo"

En el capítulo 7 (Rust), el 8 (Haskell) y este (CUDA) aparecen tres palabras que suenan
parecido y no lo son. De abajo arriba:

| Nivel | Qué es | Cuántos hay en este PC |
|---|---|---|
| **Hilo de hardware (CPU)** | un núcleo ejecutando de verdad | 12 núcleos × 2 (SMT) = **24** |
| **Hilo del sistema operativo** | lo que crea `std::thread` en Rust o `+RTS -N12` en Haskell | los que pidas; corren sobre los 24 |
| **Spark (chispa) de Haskell** | **no es un hilo**: una *nota* en una lista de tareas pendientes | los que crees (24 en el experimento 5) |
| **Hilo de CUDA (GPU)** | un hilo de verdad en la tarjeta gráfica | **decenas de miles** a la vez |

Cómo encajan en Haskell: con `+RTS -N12`, el runtime crea **12 hilos**. `parMap` crea
**24 chispas**. Los 12 hilos van tomando chispas de la lista y calculándolas: cada uno
hace unas 2. Con `-N1` no hay nadie libre para tomarlas y el hilo principal las hace él
mismo (por eso salían "fizzled").

**El programa de Haskell del capítulo 8 usó solo la CPU.** GHC compila para el procesador;
la tarjeta gráfica ni se enteró. Para usar la GPU hay que compilar código *para la GPU*,
que es lo que hace `nvcc`.

### CPU frente a GPU

| | CPU (Ryzen 9 9900X) | GPU (RTX 4070 SUPER) |
|---|---|---|
| Núcleos | 12, complejos y rápidos | **7168**, simples |
| Hilos activos a la vez | 24 | hasta **86 016** |
| Bueno para | tareas distintas y con muchas decisiones | **la misma operación** sobre muchísimos datos |

Analogía: la CPU es **12 chefs expertos**; la GPU es **7000 ayudantes** que solo saben
pelar papas, pero todos a la vez. Para un menú complicado, los chefs. Para pelar un millón
de papas, los ayudantes.

---

## 9.2 El primer programa: cada hilo se presenta

`~/code/cuda/01_hola.cu`:

```cuda
#include <cstdio>

// __global__ = esta función corre en la GPU y se lanza desde la CPU (un "kernel")
__global__ void hola() {
    int global = blockIdx.x * blockDim.x + threadIdx.x;
    printf("Hola desde el bloque %d, hilo %d -> soy el hilo global %d\n",
           blockIdx.x, threadIdx.x, global);
}

int main() {
    // <<<bloques, hilos por bloque>>>: 2 bloques de 4 hilos = 8 hilos en total
    hola<<<2, 4>>>();

    // la CPU no espera a la GPU por su cuenta: hay que pedírselo
    cudaDeviceSynchronize();

    printf("La CPU terminó\n");
    return 0;
}
```

Compilar y ejecutar:

```bash
cd ~/code/cuda && make 01_hola && ./01_hola
```

Salida en este PC:

```
Hola desde el bloque 0, hilo 0 -> soy el hilo global 0
Hola desde el bloque 0, hilo 1 -> soy el hilo global 1
Hola desde el bloque 0, hilo 2 -> soy el hilo global 2
Hola desde el bloque 0, hilo 3 -> soy el hilo global 3
Hola desde el bloque 1, hilo 0 -> soy el hilo global 4
Hola desde el bloque 1, hilo 1 -> soy el hilo global 5
Hola desde el bloque 1, hilo 2 -> soy el hilo global 6
Hola desde el bloque 1, hilo 3 -> soy el hilo global 7
La CPU terminó
```

El orden entre bloques **no está garantizado**: aquí salió ordenado, pero otro día puede
salir el bloque 1 antes que el 0. Igual que en Haskell, cada hilo da su resultado; el orden
no es parte del contrato.

> **Tropiezo real:** `undefined reference to 'main'` al hacer `make` = el archivo estaba
> vacío porque no se había guardado. Guardar (`:w`) y volver a `make`.

### Las piezas

| Pieza | Qué es |
|---|---|
| `__global__` | marca la función como **kernel**: corre en la GPU, se lanza desde la CPU |
| `<<<2, 4>>>` | lanza **2 bloques** de **4 hilos** cada uno |
| `threadIdx.x` | número del hilo *dentro de su bloque* (0..3) |
| `blockIdx.x` | número del bloque (0..1) |
| `blockDim.x` | cuántos hilos tiene cada bloque (4) |
| `gridDim.x` | cuántos bloques hay (2) |
| `cudaDeviceSynchronize()` | la CPU espera a que la GPU termine |

---

## 9.3 La jerarquía: rejilla → bloque → warp → hilo

Un lanzamiento `kernel<<<B, T>>>` crea una **rejilla** (*grid*) de `B` bloques, cada uno
con `T` hilos.

```
rejilla (grid): todo el lanzamiento
├── bloque 0 ─┬─ warp 0: hilos 0..31
│             ├─ warp 1: hilos 32..63
│             └─ ...
├── bloque 1 ─┬─ warp 0: hilos 0..31
│             └─ ...
└── ...
```

### El número global: la fórmula de todos los kernels

Cada hilo solo conoce su `threadIdx` y su `blockIdx`. Para saber "qué me toca a mí":

$$
\text{global} = \text{blockIdx.x} \times \text{blockDim.x} + \text{threadIdx.x}
$$

Es como numerar asientos de un estadio: fila × asientos por fila + asiento dentro de la
fila. Con `<<<2, 4>>>`, el hilo 1 del bloque 1 es el $1 \times 4 + 1 = 5$.

En casi todos los kernels ese número global es el **índice del dato** que procesa ese
hilo: el hilo 5 suma `a[5] + b[5]`, el hilo 6 suma `a[6] + b[6]`…

### El bloque: hilos que pueden cooperar

Los hilos de **un mismo bloque**:

- corren **en el mismo SM** (ver abajo), siempre juntos;
- comparten una memoria rápida (*shared memory*, hasta 48 KB por bloque aquí);
- pueden esperarse unos a otros con `__syncthreads()`.

Hilos de **bloques distintos** no pueden esperarse ni compartir esa memoria. Por eso la
GPU puede ejecutar los bloques en cualquier orden y en cualquier SM: son independientes.

### El SM: donde corren los bloques

La GPU está hecha de **SM** (*Streaming Multiprocessors*). La tuya tiene **56 SM** con
**128 núcleos** cada uno: $56 \times 128 = 7168$.

Al lanzar un kernel, la GPU reparte los bloques entre los 56 SM. Cada SM ejecuta
varios bloques a la vez, si le caben. Si lanzas más bloques de los que caben, los demás
esperan turno, igual que las chispas de Haskell esperando un hilo libre.

### El warp: 32 hilos en fila

Dentro de un SM, los hilos no se ejecutan de uno en uno sino en grupos de **32**, llamados
**warps**. Los 32 hilos de un warp ejecutan **la misma instrucción a la vez**, cada uno con
sus propios datos (SIMT: *single instruction, multiple threads*).

Consecuencias:

1. **Bloques de tamaño múltiplo de 32.** Un bloque de 40 hilos ocupa 2 warps
   (32 + 8), y el segundo va con 24 "asientos" vacíos que igual cuestan.
2. **Los `if` pueden salir caros.** Si en un warp la mitad de los hilos entra en el `if`
   y la otra mitad en el `else`, el warp ejecuta **las dos ramas una tras otra** (con la
   mitad de los hilos parados en cada una). Se llama *divergencia*.

Para verlo en `01_hola`: lanza `<<<1, 64>>>` y fíjate en que los hilos salen en dos
grupos, 0–31 y 32–63. Son los dos warps.

---

## 9.4 Tus límites (y cómo consultarlos)

Medido en esta RTX 4070 SUPER (arquitectura Ada, *compute capability* 8.9):

| Límite | Valor | Qué significa |
|---|---:|---|
| SM | **56** | "procesadores" de la GPU |
| Núcleos CUDA | 7168 | 56 × 128 |
| Tamaño de warp | **32** | hilos que van en fila |
| **Hilos por bloque, máximo** | **1024** | el `T` de `<<<B, T>>>` no puede pasar de aquí |
| Dimensiones de bloque (x, y, z) | 1024, 1024, 64 | y además x·y·z ≤ 1024 |
| **Bloques en la rejilla (x)** | **2 147 483 647** | $2^{31} - 1$: en la práctica, sin límite |
| Bloques en la rejilla (y, z) | 65 535 | |
| Hilos activos por SM | 1536 | = 48 warps |
| Bloques activos por SM | 24 | |
| Hilos activos en toda la GPU | 86 016 | 56 × 1536 |
| Registros por SM | 65 536 | se reparten entre los hilos activos |
| Memoria compartida por bloque | 48 KB | |
| Memoria global (VRAM) | 12 GB | |
| Caché L2 | 48 MB | |
| Reloj (boost) | 2,52 GHz | |

### El mínimo

Técnicamente `<<<1, 1>>>`: un bloque de un hilo. Funciona, pero usa **1 de los 7168
núcleos**. Y un bloque de menos de 32 hilos desperdicia el resto de su warp.

Mínimo **razonable**: bloques de **al menos 32** hilos (un warp completo), y suficientes
bloques para que los 56 SM tengan trabajo: **al menos 56**, mejor varios cientos.

### Qué pasa si te pasas

`<<<1, 2048>>>` **no hace nada y no avisa**. CUDA no lanza excepciones: el error se queda
guardado hasta que preguntas. Por eso, después de lanzar un kernel conviene comprobar:

```cuda
cudaError_t err = cudaGetLastError();
if (err != cudaSuccess) printf("Error: %s\n", cudaGetErrorString(err));
```

Con 2048 hilos por bloque imprime `invalid configuration argument`.

### Cómo consultarlos tú

**Rápido, desde la terminal:**

```bash
nvidia-smi
```

```bash
nvidia-smi -q | less
```

Muestra el nombre, la memoria, la temperatura y el consumo, pero no los límites de CUDA.

**Completo, desde un programa** (`cudaGetDeviceProperties`, así se sacó la tabla):

```cuda
#include <cstdio>

int main() {
    cudaDeviceProp p;
    cudaGetDeviceProperties(&p, 0);          // 0 = la primera GPU

    printf("Nombre: %s (cc %d.%d)\n", p.name, p.major, p.minor);
    printf("SM: %d\n", p.multiProcessorCount);
    printf("Warp: %d hilos\n", p.warpSize);
    printf("Max hilos por bloque: %d\n", p.maxThreadsPerBlock);
    printf("Max bloques (x): %d\n", p.maxGridSize[0]);
    printf("Max hilos activos por SM: %d\n", p.maxThreadsPerMultiProcessor);
    printf("Max bloques activos por SM: %d\n", p.maxBlocksPerMultiProcessor);
    printf("Registros por SM: %d\n", p.regsPerMultiprocessor);
    printf("Memoria compartida por bloque: %zu bytes\n", p.sharedMemPerBlock);
    printf("Memoria global: %zu MB\n", p.totalGlobalMem / (1024 * 1024));
    return 0;
}
```

Guárdalo como `00_info.cu` y ejecuta `make 00_info && ./00_info`.

**El oficial:** NVIDIA tiene un programa `deviceQuery` en sus ejemplos
(github.com/NVIDIA/cuda-samples) que imprime todo esto y más.

---

## 9.5 ¿Cuántos hilos por bloque elijo?

### La ocupación (*occupancy*)

Cada SM puede tener **1536 hilos activos** a la vez. La **ocupación** es qué fracción de
esos 1536 llenas. Más ocupación = más warps entre los que el SM puede alternar mientras
unos esperan datos de memoria (que es lo que más tarda). Así esconde la espera.

Cuántos bloques caben en un SM según su tamaño (límites: 1536 hilos y 24 bloques por SM):

| Hilos por bloque | Bloques por SM | Hilos activos por SM | Ocupación |
|---:|---:|---:|---:|
| 16 | 24 (tope de bloques) | 384 | 25 % (y medio warp vacío) |
| 32 | 24 (tope de bloques) | 768 | 50 % |
| 64 | 24 | 1536 | **100 %** |
| 128 | 12 | 1536 | **100 %** |
| 256 | 6 | 1536 | **100 %** |
| 512 | 3 | 1536 | **100 %** |
| 768 | 2 | 1536 | **100 %** |
| 1024 | 1 (2 ya serían 2048) | 1024 | 67 % |

Sorpresa: **el máximo (1024) no es lo mejor.** Con 1024 solo cabe un bloque por SM y
sobran 512 plazas.

### Los registros también limitan

Cada SM tiene **65 536 registros** para repartir entre sus hilos. Para tener los 1536 hilos
activos, cada hilo puede usar como mucho $65\,536 / 1536 \approx 42$ registros. Si tu kernel
necesita más (cálculos con muchas variables), caben menos hilos y baja la ocupación,
aunque el tamaño de bloque sea perfecto. `nvcc --resource-usage` te dice cuántos usa.

### Regla práctica

- **Múltiplo de 32**, siempre.
- Empieza con **256**. Es el valor por defecto de casi todo el mundo: 100 % de ocupación
  en esta GPU, y deja margen si el kernel usa muchos registros.
- Luego **mide** con 128, 256 y 512, y quédate con el más rápido. Como en Haskell con
  `-A`: la teoría orienta, la medición decide.

### ¿Cuántos bloques?

Si tienes `n` datos y `T` hilos por bloque, necesitas $\lceil n / T \rceil$ bloques
(redondeando hacia arriba, para que no quede ningún dato sin hilo):

```cuda
int T = 256;
int B = (n + T - 1) / T;     // división entera redondeando hacia arriba
kernel<<<B, T>>>(..., n);
```

Con `n = 1000` y `T = 256` salen 4 bloques = 1024 hilos: **24 hilos de más**. Por eso
todo kernel lleva una **guarda**:

```cuda
int i = blockIdx.x * blockDim.x + threadIdx.x;
if (i < n) {
    // trabajar con el dato i
}
```

Sin la guarda, los hilos 1000–1023 leerían y escribirían fuera del arreglo.

---

## 9.6 Los tres enemigos, versión GPU

Los mismos del capítulo 8, con otro nombre:

| Enemigo | En Haskell (CPU) | En CUDA (GPU) |
|---|---|---|
| **Balance** | `fib 38` era el 38 % del trabajo | hilos de un warp con trabajo distinto (*divergencia*) |
| **Memoria** | el GC frenando a los 12 núcleos | copiar datos CPU ↔ GPU, y accesos desordenados a la VRAM |
| **Granularidad** | arrancar costaba más que calcular | lanzar un kernel y copiar datos cuesta más que un cálculo pequeño |

La GPU gana cuando hay **muchísimos datos** con **la misma operación** y **pocas copias**
entre la CPU y la GPU. Sumar dos vectores de 10 elementos en la GPU es más lento que en la
CPU: el viaje de ida y vuelta de los datos cuesta más que la suma.

---

## Ejercicios

1. Con `<<<3, 5>>>`, ¿cuántos hilos hay? ¿Qué número global tiene el hilo 2 del bloque 2?
2. Quieres procesar 1 000 000 de datos con bloques de 256. ¿Cuántos bloques lanzas, y
   cuántos hilos sobran?
3. ¿Qué ocupación da un bloque de 96 hilos? (Límites: 1536 hilos y 24 bloques por SM.)
4. Lanzas `<<<1, 64>>>`. ¿En cuántos warps se ejecuta? ¿Y con `<<<1, 33>>>`?
5. ¿Por qué `<<<56, 32>>>` aprovecha mal la GPU aunque llegue a los 56 SM?

## Soluciones

1. $3 \times 5 = 15$ hilos. Hilo 2 del bloque 2: $2 \times 5 + 2 = 12$. (Y 5 no es múltiplo
   de 32: cada bloque ocupa un warp con 27 plazas vacías.)
2. $\lceil 1\,000\,000 / 256 \rceil = 3907$ bloques ($3906 \times 256 = 999\,936$, no
   alcanza). $3907 \times 256 = 1\,000\,192$ hilos: sobran **192**, que la guarda `if (i < n)`
   deja sin hacer nada.
3. Por hilos caben $1536 / 96 = 16$ bloques; por bloques, 24. Manda el menor: 16 bloques
   × 96 = 1536 hilos → **100 %**.
4. 64 hilos = **2 warps** llenos. 33 hilos = **2 warps** también: uno lleno y otro con
   1 hilo y 31 plazas vacías. Casi la mitad del trabajo de la GPU se desperdicia.
5. Cada SM recibe 1 bloque de 32 hilos = 1 warp, cuando podría tener 48. Ocupación del
   $32 / 1536 \approx 2\%$: el SM no tiene otros warps entre los que alternar mientras uno
   espera a la memoria.

## Para profundizar

- **PMPP** (*Programming Massively Parallel Processors*, Hwu, Kirk y El Hajj):
  cap. 2 (kernels, índices, suma de vectores), cap. 3 (rejillas multidimensionales),
  cap. 4 (arquitectura: SM, warps, divergencia, ocupación). Justo lo de este capítulo.
- **CUDA C++ Programming Guide** de NVIDIA (docs.nvidia.com/cuda): sección *Programming
  Model* y el apéndice *Compute Capabilities*, con la tabla de límites para cada arquitectura.
- **CUDA Occupancy Calculator**: viene integrado en Nsight Compute (`ncu`), y calcula la
  ocupación de tu kernel con sus registros y su memoria compartida reales.
- Siguiente práctica: `02_suma_vectores.cu`, un hilo por elemento con la guarda `if (i < n)`.
