#include <cstdio>
#include <cstdlib>

// ---------------------------------------------------------------------------
// Suma de dos vectores: c[i] = a[i] + b[i], un hilo por elemento.
// Es el "hola mundo" de verdad de CUDA: el primer programa que mueve datos
// entre la CPU y la GPU.
// ---------------------------------------------------------------------------

// El kernel: corre en la GPU. Cada hilo calcula UN elemento del resultado.
__global__ void suma(const float *a, const float *b, float *c, int n) {
    // número global del hilo: su "asiento" único (ver capítulo 9)
    int i = blockIdx.x * blockDim.x + threadIdx.x;

    // LA GUARDA: lanzamos más hilos que datos (redondeo hacia arriba), así que
    // los hilos sobrantes no deben tocar memoria fuera del arreglo.
    if (i < n) {
        c[i] = a[i] + b[i];
    }
}

int main() {
    int n = 1'000'000;              // un millón de elementos
    size_t bytes = n * sizeof(float);

    // ---- 1. Memoria en la CPU (el "host"): h_ = host ----
    float *h_a = (float *)malloc(bytes);
    float *h_b = (float *)malloc(bytes);
    float *h_c = (float *)malloc(bytes);
    for (int i = 0; i < n; i++) {
        h_a[i] = (float)i;          // 0, 1, 2, ...
        h_b[i] = (float)(2 * i);    // 0, 2, 4, ...
    }                               // esperamos c[i] = 3*i

    // ---- 2. Memoria en la GPU (el "device"): d_ = device ----
    float *d_a, *d_b, *d_c;
    cudaMalloc(&d_a, bytes);
    cudaMalloc(&d_b, bytes);
    cudaMalloc(&d_c, bytes);

    // ---- 3. Copiar los datos de entrada CPU -> GPU ----
    cudaMemcpy(d_a, h_a, bytes, cudaMemcpyHostToDevice);
    cudaMemcpy(d_b, h_b, bytes, cudaMemcpyHostToDevice);

    // ---- 4. Lanzar el kernel ----
    int hilos = 256;                       // hilos por bloque (100% de ocupación aquí)
    int bloques = (n + hilos - 1) / hilos; // redondeo hacia arriba: 3907 bloques
    suma<<<bloques, hilos>>>(d_a, d_b, d_c, n);

    // revisar si el lanzamiento falló (CUDA no lanza excepciones)
    cudaError_t err = cudaGetLastError();
    if (err != cudaSuccess) {
        printf("Error al lanzar: %s\n", cudaGetErrorString(err));
        return 1;
    }

    // ---- 5. Copiar el resultado GPU -> CPU ----
    // cudaMemcpy espera a que el kernel termine, así que no hace falta
    // cudaDeviceSynchronize() aparte.
    cudaMemcpy(h_c, d_c, bytes, cudaMemcpyDeviceToHost);

    // ---- 6. Comprobar que está bien ----
    int errores = 0;
    for (int i = 0; i < n; i++) {
        if (h_c[i] != 3.0f * i) errores++;
    }
    printf("n = %d, bloques = %d, hilos/bloque = %d\n", n, bloques, hilos);
    printf("c[0]=%.0f  c[1]=%.0f  c[%d]=%.0f\n", h_c[0], h_c[1], n - 1, h_c[n - 1]);
    printf(errores == 0 ? "OK: todos correctos\n" : "FALLO: %d errores\n", errores);

    // ---- 7. Liberar memoria (GPU y CPU) ----
    cudaFree(d_a); cudaFree(d_b); cudaFree(d_c);
    free(h_a); free(h_b); free(h_c);
    return 0;
}
