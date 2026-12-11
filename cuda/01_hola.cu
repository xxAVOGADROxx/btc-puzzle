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
