NVCC  = nvcc
FLAGS = -O2 -arch=sm_89      # sm_89 = tu RTX 4070 SUPER

%: %.cu
	$(NVCC) $(FLAGS) $< -o $@
