#include <cstdio>
#include <cstdlib>
#include <chrono>

// ---------------------------------------------------------------------------
// Mismo cálculo que 02 (c = a + b), pero cronometrando tres cosas:
//   1. la CPU sola
//   2. la GPU solo el kernel (lo que se ve en los folletos)
//   3. la GPU contando las copias CPU<->GPU (lo que de verdad tarda)
// ---------------------------------------------------------------------------

__global__ void suma(const float *a, const float *b, float *c, int n) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < n) c[i] = a[i] + b[i];
}

// la misma suma, en la CPU, un elemento tras otro
void suma_cpu(const float *a, const float *b, float *c, int n) {
    for (int i = 0; i < n; i++) c[i] = a[i] + b[i];
}

int main() {
    int n = 50'000'000;             // 50 millones
    size_t bytes = n * sizeof(float);

    float *h_a = (float *)malloc(bytes);
    float *h_b = (float *)malloc(bytes);
    float *h_c = (float *)malloc(bytes);
    for (int i = 0; i < n; i++) { h_a[i] = (float)i; h_b[i] = 2.0f * i; }

    // ---------- 1. CPU ----------
    auto t0 = std::chrono::high_resolution_clock::now();
    suma_cpu(h_a, h_b, h_c, n);
    auto t1 = std::chrono::high_resolution_clock::now();
    double ms_cpu = std::chrono::duration<double, std::milli>(t1 - t0).count();

    // ---------- GPU ----------
    float *d_a, *d_b, *d_c;
    cudaMalloc(&d_a, bytes); cudaMalloc(&d_b, bytes); cudaMalloc(&d_c, bytes);

    // los eventos CUDA miden tiempo DENTRO de la GPU, con precisión
    cudaEvent_t ini, fin;
    cudaEventCreate(&ini); cudaEventCreate(&fin);

    int hilos = 256;
    int bloques = (n + hilos - 1) / hilos;

    // ---------- 2. GPU: con copias (el tiempo honesto) ----------
    cudaEventRecord(ini);
    cudaMemcpy(d_a, h_a, bytes, cudaMemcpyHostToDevice);
    cudaMemcpy(d_b, h_b, bytes, cudaMemcpyHostToDevice);
    suma<<<bloques, hilos>>>(d_a, d_b, d_c, n);
    cudaMemcpy(h_c, d_c, bytes, cudaMemcpyDeviceToHost);
    cudaEventRecord(fin);
    cudaEventSynchronize(fin);
    float ms_gpu_total = 0;
    cudaEventElapsedTime(&ms_gpu_total, ini, fin);

    // ---------- 3. GPU: solo el kernel (los datos ya están en la GPU) ----------
    cudaEventRecord(ini);
    suma<<<bloques, hilos>>>(d_a, d_b, d_c, n);
    cudaEventRecord(fin);
    cudaEventSynchronize(fin);
    float ms_gpu_kernel = 0;
    cudaEventElapsedTime(&ms_gpu_kernel, ini, fin);

    // ---------- resultados ----------
    printf("n = %d elementos (%.0f MB por vector)\n", n, bytes / 1e6);
    printf("1. CPU (12... en realidad 1 hilo):   %8.2f ms\n", ms_cpu);
    printf("2. GPU con copias ida y vuelta:      %8.2f ms  -> %.1fx vs CPU\n",
           ms_gpu_total, ms_cpu / ms_gpu_total);
    printf("3. GPU solo el kernel:               %8.2f ms  -> %.0fx vs CPU\n",
           ms_gpu_kernel, ms_cpu / ms_gpu_kernel);
    printf("   (copiar los datos fue %.2f ms, el %.0f%% del tiempo honesto)\n",
           ms_gpu_total - ms_gpu_kernel,
           100.0 * (ms_gpu_total - ms_gpu_kernel) / ms_gpu_total);

    cudaEventDestroy(ini); cudaEventDestroy(fin);
    cudaFree(d_a); cudaFree(d_b); cudaFree(d_c);
    free(h_a); free(h_b); free(h_c);
    return 0;
}
