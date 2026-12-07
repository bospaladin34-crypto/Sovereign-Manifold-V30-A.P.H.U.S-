---
name: act-omega-silicon-hillclimb
description: >-
  Zero-Python Rust TigerStyle + 0xSero interleaved A-B-A silicon optimization
  workflow for ACT-Omega across garlock00 (i5-12450HX AVX2 + RTX 3050 6GB sm_86),
  Google Pixel 10 (Tensor G5 ARMv9.2 SMMLA + PowerVR SG=128 Unified Store + 4.543 TOPS buenos TPU),
  and Google Pixel 8 (Tensor G3 9c SMMLA + Mali-G715 MC7 SG=16). Use whenever
  benchmarking or hill-climbing compute, KV-cache, or SH-XI kernels.
---

# ACT-Omega Zero-Python Silicon Hill-Climb & TigerStyle A-B-A Skill (`v75.0.0`)

## 1. Pre-Edit Roofline Bound (`THEORY` Gate)
1. Before editing any kernel, compute both analytical ceilings from measured hardware constants:
   - **Memory-Bandwidth Ceiling**: `t_mem = bytes_transferred_per_step / measured_stream_bw`
   - **Compute Ceiling**: `t_comp = total_ops_per_step / (0.50 * peak_hw_ops_per_sec)`
2. Identify the active bottleneck (`bandwidth-bound` vs. `compute-bound`) and change **strictly one lever per trial** (`SingleLeverPatch`).

## 2. Architecture-Specific Silicon Laws (Empirically Sealed in `T422..T433`)
1. **NVIDIA Ampere `GA107` (`sm_86`, `SG = 32`, `RTX 3050 6GB`)**:
   - Use bank-conflict-free Shared SRAM (`sA[32][33] + sB[64][33] = 12,672 B`) + `4x8` register tiles on `OpUDotAccSat` (`2.245 TOPS` GEMM, `98.1%` of `2.342 TOPS` raw `UDot4`) and PCIe 4.0 ReBAR (`vk_mem_flags = 7`) with `2,048 B` `vmovntdqa` Top-8 readback.
2. **Imagination PowerVR `DXT-48-1536` (`SG = 128`, Google Pixel 10)**:
   - Enforce **`0` bytes of shared Common Store** and **`0` `OpControlBarrier` instructions**, pure `VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT` (`0x1`) + coherent staging (`0xf`), full-slot `local_size_x = 128` pure-SSA registers (`512 KB` Unified Store), and host `^ 0x80808080u` pre-biasing onto unsigned hardware `OpUDotAccSat`.
3. **ARM Valhall `Mali-G715 MC7` (`SG = 16`, Google Pixel 8)**:
   - Chain Stage-2 Top-8 reduction (`SPV_TOPK8`) directly behind `SPV_E8KV` in the same `VkCommandBuffer` inside Mali's `4.0 MB` hardware L2 cache (`1,024x` readback compression `2 MiB -> 2 KiB`) while co-scheduling `9c` `AtomicU64` 4-row ARMv9 SMMLA work-stealing (`1+4+4` emergent topology).
4. **Hybrid CPU Submitter Partitioning**:
   - Always reserve the single lowest-GOPS LITTLE/E-core (`io_ecore` on Alder Lake-HX `11t+1e`, `vCPU_min` on Tensor G5 `7c+1g`) for Vulkan/NVMe/RPC submission and park compute workers on zero-spin `Condvar` gates.

## 3. TigerStyle & Zero-Python Verification Rules
1. **Zero Python**: Never write or run `.py` harnesses; compile Rust benchmarks with `rustc --edition 2021 -O -C target-cpu=native -D warnings`.
2. **TigerStyle Invariants**: Power-of-two static rings (`(tail + 1) & (cap - 1)`), `0` post-init heap allocations on hot paths, bounded loops, and `>= 2` paired assertions per function.
3. **Serialized Interleaved `Control A1 -> Candidate B -> Control A2` Gate**:
   - Run `>= 6` interleaved passes after warmup, record `hub_server_active` (`pgrep -f antigravity-hub-server`) on AVF guests, verify bit-exact `FNV-1a` / `0-ULP` + `3`-depth (`10%`, `50%`, `95%`) needle parity on pre-poisoned output buffers, and commit **iff** 512-resample bootstrap `95% CI lower bound > 1.0` with `0` Page's `CUSUM` breaches.
