# Ejemplos de CUDA

Acompañan a los capítulos 9+ del diario. GPU usada: NVIDIA RTX 4070 SUPER (`sm_89`).

| Archivo | Qué enseña |
|---|---|
| `01_hola.cu` | el primer kernel: cada hilo imprime su número global (bloques e hilos) |
| `02_suma_vectores.cu` | un hilo por elemento, la guarda `if (i < n)`, copias CPU↔GPU |
| `03_tiempo_gpu_cpu.cu` | cronometrar CPU vs GPU; por qué copiar datos domina el tiempo |

## Compilar y ejecutar

```bash
make 02_suma_vectores && ./02_suma_vectores
```

`compile_flags.txt` es para el LSP (clangd) en el editor; no lo usa `nvcc`.
