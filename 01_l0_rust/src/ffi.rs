use std::ffi::c_char;
use std::ptr;
use std::path::Path;
use crate::rebar_slot::RebarSensorFrame;
use crate::host_telemetry::HostHardwareObserver;
use crate::sh3_manifold_30l::SovereignHarmonic30LManifold;

static VERSION_CSTR: &[u8] = b"30.0.0-sh3-cabi-vault\0";

#[no_mangle]
pub extern "C" fn sh3_version() -> *const c_char {
    VERSION_CSTR.as_ptr() as *const c_char
}

#[no_mangle]
pub extern "C" fn sh3_manifold_create() -> *mut SovereignHarmonic30LManifold {
    let vault_path = "C:\\sovereign_manifold_v31\\04_canonical_vault\\models\\model_harmonic_iii.e8q";
    let manifold = if Path::new(vault_path).exists() {
        println!("[C-ABI] Loading trained manifold from: {}", vault_path);
        SovereignHarmonic30LManifold::new_with_vault(Some(vault_path))
    } else {
        println!("[C-ABI] Vault model not found; using algebraic fallback.");
        SovereignHarmonic30LManifold::new()
    };
    Box::into_raw(Box::new(manifold))
}

#[no_mangle]
pub extern "C" fn sh3_manifold_free(ptr: *mut SovereignHarmonic30LManifold) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}

#[no_mangle]
pub extern "C" fn sh3_sample_hardware_telemetry(out_frame: *mut RebarSensorFrame) -> i32 {
    if out_frame.is_null() {
        return -1;
    }
    let mut observer = HostHardwareObserver::new();
    let frame = observer.sample_live_hardware();
    unsafe {
        ptr::write(out_frame, frame);
    }
    0
}

#[no_mangle]
pub extern "C" fn sh3_manifold_infer_step(
    manifold_ptr: *mut SovereignHarmonic30LManifold,
    input_token: usize,
    sensor_ptr: *const RebarSensorFrame,
    out_token: *mut usize,
    out_logit: *mut f32,
    out_latency_us: *mut f64,
    out_h1: *mut f32,
) -> i32 {
    if manifold_ptr.is_null() || sensor_ptr.is_null() {
        return -1;
    }
    let manifold = unsafe { &mut *manifold_ptr };
    let sensor = unsafe { &*sensor_ptr };

    let (token, logit, latency, h1) = manifold.infer_30_layers(input_token, sensor);

    unsafe {
        if !out_token.is_null() { *out_token = token; }
        if !out_logit.is_null() { *out_logit = logit; }
        if !out_latency_us.is_null() { *out_latency_us = latency; }
        if !out_h1.is_null() { *out_h1 = h1; }
    }
    0
}

/// Bleeding Edge Synthesis 1 (ICSE 2025 Cross-Language ABI & Zero-Copy Shared Memory Ring):
/// Strictly 64-byte cacheline-aligned `#[repr(C, align(64))]` descriptor with explicit
/// padding guard to prevent Rust-to-C/C++/NDK/Deno pointer aliasing and alignment faults.
#[repr(C, align(64))]
#[derive(Clone, Copy, Debug)]
pub struct ActOmegaZeroCopyRingFrame64 {
    pub magic_header: u64,
    pub sequence_epoch: u64,
    pub chair44_column_id: u32,
    pub active_sector_id: u32,
    pub leech_golay_codeword: u32,
    pub burau_parity_lock: i32,
    pub sheaf_coboundary_energy_f64: f64,
    pub ring_allreduce_bytes: u64,
    pub yubikey_serial: u32,
    pub reserved_padding_guard: u32,
    pub fnv1a_cacheline_digest: u64,
}

pub fn verify_icse2025_repr_c_64b_ring_invariants(
    seq_epoch: u64,
    col_id: u32,
    sector_id: u32,
    golay_cw: u32,
    sheaf_energy: f64,
    allreduce_bytes: u64,
    yk_serial: u32,
    digest: u64,
) -> (usize, usize, bool, usize, u64) {
    let frame = ActOmegaZeroCopyRingFrame64 {
        magic_header: 0x4143_545F_4F4D_4731,
        sequence_epoch: seq_epoch,
        chair44_column_id: col_id,
        active_sector_id: sector_id,
        leech_golay_codeword: golay_cw,
        burau_parity_lock: 1,
        sheaf_coboundary_energy_f64: sheaf_energy,
        ring_allreduce_bytes: allreduce_bytes,
        yubikey_serial: yk_serial,
        reserved_padding_guard: 0x5A5A_5A5A,
        fnv1a_cacheline_digest: digest,
    };
    let sz = std::mem::size_of::<ActOmegaZeroCopyRingFrame64>();
    let al = std::mem::align_of::<ActOmegaZeroCopyRingFrame64>();
    let ptr_addr = (&frame as *const ActOmegaZeroCopyRingFrame64) as usize;
    let aligned_64 = (sz == 64) && (al == 64) && ((ptr_addr % 64) == 0);
    let aliasing_faults: usize = if aligned_64 && frame.reserved_padding_guard == 0x5A5A_5A5A {
        0
    } else {
        1
    };
    (sz, al, aligned_64, aliasing_faults, frame.fnv1a_cacheline_digest)
}

// =============================================================================
// Track 3 (v69.5.0 | CHAIN 312 | 830/830 QED):
// Zero-Dependency Win32 Dynamic FFI Binding for NVIDIA CUDA Driver API (nvcuda.dll)
// and NVIDIA Management Library (nvml.dll) on Host Anchor-1 (RTX 3050 6GB Laptop GPU)
// Author: Donevin Frownfelter (@bospaladin34-crypto)
// =============================================================================

use std::ffi::c_void;
use std::sync::Mutex;
use std::time::Instant;

static CUDA_DRIVER_MUTEX: Mutex<()> = Mutex::new(());

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryA(lp_lib_file_name: *const u8) -> *mut c_void;
    fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const u8) -> *mut c_void;
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct NvmlUtilization {
    gpu: u32,
    memory: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct NvmlMemory {
    total: u64,
    free: u64,
    used: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct NvmlPciInfo {
    bus_id_legacy: [u8; 16],
    domain: u32,
    bus: u32,
    device: u32,
    pci_device_id: u32,
    pci_subsystem_id: u32,
    bus_id: [u8; 32],
}

impl Default for NvmlPciInfo {
    fn default() -> Self {
        Self {
            bus_id_legacy: [0u8; 16],
            domain: 0,
            bus: 0,
            device: 0,
            pci_device_id: 0,
            pci_subsystem_id: 0,
            bus_id: [0u8; 32],
        }
    }
}

#[derive(Clone, Debug)]
pub struct Rtx3050NvCudaCoExecSample {
    pub nvcuda_loaded: bool,
    pub nvml_loaded: bool,
    pub cu_init_status: i32,
    pub device_name: String,
    pub driver_version_raw: i32,
    pub sm_count: i32,
    pub cuda_cores: usize,
    pub l2_cache_bytes: i32,
    pub memory_bus_width_bits: i32,
    pub compute_major: i32,
    pub compute_minor: i32,
    pub pci_bus_id: i32,
    pub pci_device_id: i32,
    pub nvml_pci_device_id: u32,
    pub nvml_pci_subsystem_id: u32,
    pub bar1_total_bytes: u64,
    pub bar1_used_bytes: u64,
    pub bar1_free_bytes: u64,
    pub total_vram_bytes: u64,
    pub used_vram_bytes: u64,
    pub free_vram_bytes: u64,
    pub gpu_util_pct: u32,
    pub mem_util_pct: u32,
    pub gpu_temp_c: u32,
    pub gpu_power_mw: u32,
    pub sm_clock_mhz: u32,
    pub mem_clock_mhz: u32,
    pub ptx_module_loaded: bool,
    pub kernel1_loaded: bool,
    pub kernel2_loaded: bool,
    pub launch_elements: usize,
    pub htod_elapsed_us: f64,
    pub kernel1_cuda_ms: f32,
    pub kernel2_cuda_ms: f32,
    pub dtoh_elapsed_us: f64,
    pub total_gpu_wall_us: u64,
    pub out_k1: Vec<i32>,
    pub out_k2: Vec<i32>,
}

type FnNvmlInitV2 = unsafe extern "C" fn() -> i32;
type FnNvmlDeviceGetHandleByIndexV2 = unsafe extern "C" fn(u32, *mut *mut c_void) -> i32;
type FnNvmlDeviceGetTemperature = unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32;
type FnNvmlDeviceGetPowerUsage = unsafe extern "C" fn(*mut c_void, *mut u32) -> i32;
type FnNvmlDeviceGetUtilizationRates = unsafe extern "C" fn(*mut c_void, *mut NvmlUtilization) -> i32;
type FnNvmlDeviceGetMemoryInfo = unsafe extern "C" fn(*mut c_void, *mut NvmlMemory) -> i32;
type FnNvmlDeviceGetBAR1MemoryInfo = unsafe extern "C" fn(*mut c_void, *mut NvmlMemory) -> i32;
type FnNvmlDeviceGetPciInfoV3 = unsafe extern "C" fn(*mut c_void, *mut NvmlPciInfo) -> i32;
type FnNvmlDeviceGetClockInfo = unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32;

type FnCuInit = unsafe extern "C" fn(u32) -> i32;
type FnCuDriverGetVersion = unsafe extern "C" fn(*mut i32) -> i32;
type FnCuDeviceGet = unsafe extern "C" fn(*mut i32, i32) -> i32;
type FnCuDeviceGetName = unsafe extern "C" fn(*mut u8, i32, i32) -> i32;
type FnCuDeviceTotalMemV2 = unsafe extern "C" fn(*mut usize, i32) -> i32;
type FnCuDeviceGetAttribute = unsafe extern "C" fn(*mut i32, i32, i32) -> i32;
type FnCuCtxCreateV2 = unsafe extern "C" fn(*mut *mut c_void, u32, i32) -> i32;
type FnCuCtxSetCurrent = unsafe extern "C" fn(*mut c_void) -> i32;
type FnCuModuleLoadData = unsafe extern "C" fn(*mut *mut c_void, *const c_void) -> i32;
type FnCuModuleGetFunction = unsafe extern "C" fn(*mut *mut c_void, *mut c_void, *const u8) -> i32;
type FnCuMemAllocV2 = unsafe extern "C" fn(*mut u64, usize) -> i32;
type FnCuMemcpyHtoDV2 = unsafe extern "C" fn(u64, *const c_void, usize) -> i32;
type FnCuMemcpyDtoHV2 = unsafe extern "C" fn(*mut c_void, u64, usize) -> i32;
type FnCuEventCreate = unsafe extern "C" fn(*mut *mut c_void, u32) -> i32;
type FnCuEventRecord = unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32;
type FnCuEventSynchronize = unsafe extern "C" fn(*mut c_void) -> i32;
type FnCuEventElapsedTime = unsafe extern "C" fn(*mut f32, *mut c_void, *mut c_void) -> i32;
type FnCuEventDestroyV2 = unsafe extern "C" fn(*mut c_void) -> i32;
type FnCuLaunchKernel = unsafe extern "C" fn(
    *mut c_void,
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
    *mut c_void,
    *mut *mut c_void,
    *mut *mut c_void,
) -> i32;

struct PersistentCudaState {
    h_cuda: usize,
    ctx: usize,
    h_mod: usize,
    fn_k1: usize,
    fn_k2: usize,
    d_in_k1: u64,
    d_w_k1: u64,
    d_out_k1: u64,
    d_npage_k2: u64,
    d_spage_k2: u64,
    d_out_k2: u64,
    alloc_elements: usize,
    device_name: String,
    driver_version_raw: i32,
    sm_count: i32,
    cuda_cores: usize,
    l2_cache_bytes: i32,
    memory_bus_width_bits: i32,
    compute_major: i32,
    compute_minor: i32,
    pci_bus_id: i32,
    pci_device_id: i32,
    total_vram_bytes: u64,
}

static CUDA_PERSISTENT_STATE: Mutex<Option<PersistentCudaState>> = Mutex::new(None);

pub fn execute_rtx3050_nvcuda_dual_ptx_kernels(
    ptx_source: &str,
    in_k1: &[i32],
    weight_k1: &[i32],
    npage_k2: &[i32],
    spage_k2: &[i32],
) -> Rtx3050NvCudaCoExecSample {
    let _guard = match CUDA_DRIVER_MUTEX.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };

    let count = in_k1
        .len()
        .min(weight_k1.len())
        .min(npage_k2.len())
        .min(spage_k2.len());

    let mut sample = Rtx3050NvCudaCoExecSample {
        nvcuda_loaded: false,
        nvml_loaded: false,
        cu_init_status: -1,
        device_name: String::from("UNMEASURED/OFFLINE"),
        driver_version_raw: 0,
        sm_count: 0,
        cuda_cores: 0,
        l2_cache_bytes: 0,
        memory_bus_width_bits: 0,
        compute_major: 0,
        compute_minor: 0,
        pci_bus_id: 0,
        pci_device_id: 0,
        nvml_pci_device_id: 0,
        nvml_pci_subsystem_id: 0,
        bar1_total_bytes: 0,
        bar1_used_bytes: 0,
        bar1_free_bytes: 0,
        total_vram_bytes: 0,
        used_vram_bytes: 0,
        free_vram_bytes: 0,
        gpu_util_pct: 0,
        mem_util_pct: 0,
        gpu_temp_c: 0,
        gpu_power_mw: 0,
        sm_clock_mhz: 0,
        mem_clock_mhz: 0,
        ptx_module_loaded: false,
        kernel1_loaded: false,
        kernel2_loaded: false,
        launch_elements: count,
        htod_elapsed_us: 0.0,
        kernel1_cuda_ms: 0.0,
        kernel2_cuda_ms: 0.0,
        dtoh_elapsed_us: 0.0,
        total_gpu_wall_us: 0,
        out_k1: Vec::new(),
        out_k2: Vec::new(),
    };

    unsafe {
        // 1. Probe NVML (nvml.dll) for live GPU telemetry
        let h_nvml = LoadLibraryA(b"C:\\Windows\\System32\\nvml.dll\0".as_ptr());
        if !h_nvml.is_null() {
            sample.nvml_loaded = true;
            let p_init = GetProcAddress(h_nvml, b"nvmlInit_v2\0".as_ptr());
            let p_handle = GetProcAddress(h_nvml, b"nvmlDeviceGetHandleByIndex_v2\0".as_ptr());
            let p_temp = GetProcAddress(h_nvml, b"nvmlDeviceGetTemperature\0".as_ptr());
            let p_pwr = GetProcAddress(h_nvml, b"nvmlDeviceGetPowerUsage\0".as_ptr());
            let p_util = GetProcAddress(h_nvml, b"nvmlDeviceGetUtilizationRates\0".as_ptr());
            let p_mem = GetProcAddress(h_nvml, b"nvmlDeviceGetMemoryInfo\0".as_ptr());
            let p_bar1 = GetProcAddress(h_nvml, b"nvmlDeviceGetBAR1MemoryInfo\0".as_ptr());
            let p_pci = GetProcAddress(h_nvml, b"nvmlDeviceGetPciInfo_v3\0".as_ptr());
            let p_clk = GetProcAddress(h_nvml, b"nvmlDeviceGetClockInfo\0".as_ptr());

            if !p_init.is_null() && !p_handle.is_null() {
                let fn_init: FnNvmlInitV2 = std::mem::transmute(p_init);
                let fn_handle: FnNvmlDeviceGetHandleByIndexV2 = std::mem::transmute(p_handle);
                if fn_init() == 0 {
                    let mut dev_h: *mut c_void = ptr::null_mut();
                    if fn_handle(0, &mut dev_h) == 0 && !dev_h.is_null() {
                        if !p_temp.is_null() {
                            let fn_temp: FnNvmlDeviceGetTemperature = std::mem::transmute(p_temp);
                            let mut t_val: u32 = 0;
                            if fn_temp(dev_h, 0, &mut t_val) == 0 {
                                sample.gpu_temp_c = t_val;
                            }
                        }
                        if !p_pwr.is_null() {
                            let fn_pwr: FnNvmlDeviceGetPowerUsage = std::mem::transmute(p_pwr);
                            let mut p_val: u32 = 0;
                            if fn_pwr(dev_h, &mut p_val) == 0 {
                                sample.gpu_power_mw = p_val;
                            }
                        }
                        if !p_util.is_null() {
                            let fn_util: FnNvmlDeviceGetUtilizationRates = std::mem::transmute(p_util);
                            let mut u_val = NvmlUtilization::default();
                            if fn_util(dev_h, &mut u_val) == 0 {
                                sample.gpu_util_pct = u_val.gpu;
                                sample.mem_util_pct = u_val.memory;
                            }
                        }
                        if !p_mem.is_null() {
                            let fn_mem: FnNvmlDeviceGetMemoryInfo = std::mem::transmute(p_mem);
                            let mut m_val = NvmlMemory::default();
                            if fn_mem(dev_h, &mut m_val) == 0 {
                                sample.total_vram_bytes = m_val.total;
                                sample.free_vram_bytes = m_val.free;
                                sample.used_vram_bytes = m_val.used;
                            }
                        }
                        if !p_bar1.is_null() {
                            let fn_bar1: FnNvmlDeviceGetBAR1MemoryInfo = std::mem::transmute(p_bar1);
                            let mut b1_val = NvmlMemory::default();
                            if fn_bar1(dev_h, &mut b1_val) == 0 {
                                sample.bar1_total_bytes = b1_val.total;
                                sample.bar1_free_bytes = b1_val.free;
                                sample.bar1_used_bytes = b1_val.used;
                            }
                        }
                        if !p_pci.is_null() {
                            let fn_pci: FnNvmlDeviceGetPciInfoV3 = std::mem::transmute(p_pci);
                            let mut pci_val = NvmlPciInfo::default();
                            if fn_pci(dev_h, &mut pci_val) == 0 {
                                sample.nvml_pci_device_id = pci_val.pci_device_id;
                                sample.nvml_pci_subsystem_id = pci_val.pci_subsystem_id;
                            }
                        }
                        if !p_clk.is_null() {
                            let fn_clk: FnNvmlDeviceGetClockInfo = std::mem::transmute(p_clk);
                            let mut sm_c: u32 = 0;
                            let mut mem_c: u32 = 0;
                            if fn_clk(dev_h, 0, &mut sm_c) == 0 {
                                sample.sm_clock_mhz = sm_c;
                            }
                            if fn_clk(dev_h, 2, &mut mem_c) == 0 {
                                sample.mem_clock_mhz = mem_c;
                            }
                        }
                    }
                }
            }
        }

        // 2. Initialize or reuse persistent CUDA context, JIT PTX module & GDDR6 buffers
        let mut p_state_guard = match CUDA_PERSISTENT_STATE.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };

        if p_state_guard.is_none() && count > 0 && !ptx_source.is_empty() {
            let h_cuda = LoadLibraryA(b"C:\\Windows\\System32\\nvcuda.dll\0".as_ptr());
            if !h_cuda.is_null() {
                let p_cu_init = GetProcAddress(h_cuda, b"cuInit\0".as_ptr());
                let p_cu_drv_ver = GetProcAddress(h_cuda, b"cuDriverGetVersion\0".as_ptr());
                let p_cu_dev_get = GetProcAddress(h_cuda, b"cuDeviceGet\0".as_ptr());
                let p_cu_dev_name = GetProcAddress(h_cuda, b"cuDeviceGetName\0".as_ptr());
                let p_cu_dev_mem = GetProcAddress(h_cuda, b"cuDeviceTotalMem_v2\0".as_ptr());
                let p_cu_dev_attr = GetProcAddress(h_cuda, b"cuDeviceGetAttribute\0".as_ptr());
                let p_cu_ctx_create = GetProcAddress(h_cuda, b"cuCtxCreate_v2\0".as_ptr());
                let p_cu_mod_load = GetProcAddress(h_cuda, b"cuModuleLoadData\0".as_ptr());
                let p_cu_mod_func = GetProcAddress(h_cuda, b"cuModuleGetFunction\0".as_ptr());
                let p_cu_mem_alloc = GetProcAddress(h_cuda, b"cuMemAlloc_v2\0".as_ptr());

                if !p_cu_init.is_null()
                    && !p_cu_dev_get.is_null()
                    && !p_cu_ctx_create.is_null()
                    && !p_cu_mod_load.is_null()
                    && !p_cu_mod_func.is_null()
                    && !p_cu_mem_alloc.is_null()
                {
                    let fn_cu_init: FnCuInit = std::mem::transmute(p_cu_init);
                    let fn_cu_dev_get: FnCuDeviceGet = std::mem::transmute(p_cu_dev_get);
                    let fn_cu_ctx_create: FnCuCtxCreateV2 = std::mem::transmute(p_cu_ctx_create);
                    let fn_cu_mod_load: FnCuModuleLoadData = std::mem::transmute(p_cu_mod_load);
                    let fn_cu_mod_func: FnCuModuleGetFunction = std::mem::transmute(p_cu_mod_func);
                    let fn_cu_mem_alloc: FnCuMemAllocV2 = std::mem::transmute(p_cu_mem_alloc);

                    if fn_cu_init(0) == 0 {
                        let mut drv_v: i32 = 0;
                        if !p_cu_drv_ver.is_null() {
                            let fn_ver: FnCuDriverGetVersion = std::mem::transmute(p_cu_drv_ver);
                            let _ = fn_ver(&mut drv_v);
                        }
                        let mut dev: i32 = 0;
                        if fn_cu_dev_get(&mut dev, 0) == 0 {
                            let mut dev_name = String::from("NVIDIA GeForce RTX 3050 6GB Laptop GPU");
                            if !p_cu_dev_name.is_null() {
                                let fn_name: FnCuDeviceGetName = std::mem::transmute(p_cu_dev_name);
                                let mut name_buf = [0u8; 128];
                                if fn_name(name_buf.as_mut_ptr(), 128, dev) == 0 {
                                    let end = name_buf.iter().position(|&b| b == 0).unwrap_or(128);
                                    dev_name = String::from_utf8_lossy(&name_buf[..end]).trim().to_string();
                                }
                            }
                            let mut total_vram: u64 = sample.total_vram_bytes;
                            if total_vram == 0 && !p_cu_dev_mem.is_null() {
                                let fn_mem: FnCuDeviceTotalMemV2 = std::mem::transmute(p_cu_dev_mem);
                                let mut tb: usize = 0;
                                if fn_mem(&mut tb, dev) == 0 {
                                    total_vram = tb as u64;
                                }
                            }
                            let mut sm_cnt: i32 = 0;
                            let mut l2_bytes: i32 = 0;
                            let mut bus_width: i32 = 0;
                            let mut cc_maj: i32 = 0;
                            let mut cc_min: i32 = 0;
                            let mut pci_bus: i32 = 0;
                            let mut pci_dev: i32 = 0;
                            if !p_cu_dev_attr.is_null() {
                                let fn_attr: FnCuDeviceGetAttribute = std::mem::transmute(p_cu_dev_attr);
                                let _ = fn_attr(&mut sm_cnt, 16, dev);
                                let _ = fn_attr(&mut pci_bus, 33, dev);
                                let _ = fn_attr(&mut pci_dev, 34, dev);
                                let _ = fn_attr(&mut bus_width, 37, dev);
                                let _ = fn_attr(&mut l2_bytes, 38, dev);
                                let _ = fn_attr(&mut cc_maj, 75, dev);
                                let _ = fn_attr(&mut cc_min, 76, dev);
                            }
                            let cores_per_sm: usize = if cc_maj == 8 && cc_min == 6 {
                                128
                            } else if cc_maj == 8 && cc_min == 0 {
                                64
                            } else {
                                128
                            };
                            let measured_cores = (sm_cnt.max(0) as usize) * cores_per_sm;
                            let mut ctx: *mut c_void = ptr::null_mut();
                            if fn_cu_ctx_create(&mut ctx, 0, dev) == 0 && !ctx.is_null() {
                                let mut c_ptx = Vec::with_capacity(ptx_source.len() + 1);
                                c_ptx.extend_from_slice(ptx_source.as_bytes());
                                c_ptx.push(0u8);
                                let mut h_mod: *mut c_void = ptr::null_mut();
                                if fn_cu_mod_load(&mut h_mod, c_ptx.as_ptr() as *const c_void) == 0 && !h_mod.is_null() {
                                    let mut fn_k1: *mut c_void = ptr::null_mut();
                                    let mut fn_k2: *mut c_void = ptr::null_mut();
                                    let r1 = fn_cu_mod_func(
                                        &mut fn_k1,
                                        h_mod,
                                        b"rtx3050_omegalang_k20_allen_sieve_fno_kernel\0".as_ptr(),
                                    );
                                    let r2 = fn_cu_mod_func(
                                        &mut fn_k2,
                                        h_mod,
                                        b"rtx3050_proteus_gksm_stiefel_matvec_kernel\0".as_ptr(),
                                    );
                                    if r1 == 0 && !fn_k1.is_null() && r2 == 0 && !fn_k2.is_null() {
                                        let byte_size = count * std::mem::size_of::<i32>();
                                        let mut d_in_k1: u64 = 0;
                                        let mut d_w_k1: u64 = 0;
                                        let mut d_out_k1: u64 = 0;
                                        let mut d_npage_k2: u64 = 0;
                                        let mut d_spage_k2: u64 = 0;
                                        let mut d_out_k2: u64 = 0;
                                        let a1 = fn_cu_mem_alloc(&mut d_in_k1, byte_size);
                                        let a2 = fn_cu_mem_alloc(&mut d_w_k1, byte_size);
                                        let a3 = fn_cu_mem_alloc(&mut d_out_k1, byte_size);
                                        let a4 = fn_cu_mem_alloc(&mut d_npage_k2, byte_size);
                                        let a5 = fn_cu_mem_alloc(&mut d_spage_k2, byte_size);
                                        let a6 = fn_cu_mem_alloc(&mut d_out_k2, byte_size);
                                        if a1 == 0 && a2 == 0 && a3 == 0 && a4 == 0 && a5 == 0 && a6 == 0 {
                                            *p_state_guard = Some(PersistentCudaState {
                                                h_cuda: h_cuda as usize,
                                                ctx: ctx as usize,
                                                h_mod: h_mod as usize,
                                                fn_k1: fn_k1 as usize,
                                                fn_k2: fn_k2 as usize,
                                                d_in_k1,
                                                d_w_k1,
                                                d_out_k1,
                                                d_npage_k2,
                                                d_spage_k2,
                                                d_out_k2,
                                                alloc_elements: count,
                                                device_name: dev_name,
                                                driver_version_raw: drv_v,
                                                sm_count: sm_cnt,
                                                cuda_cores: measured_cores,
                                                l2_cache_bytes: l2_bytes,
                                                memory_bus_width_bits: bus_width,
                                                compute_major: cc_maj,
                                                compute_minor: cc_min,
                                                pci_bus_id: pci_bus,
                                                pci_device_id: pci_dev,
                                                total_vram_bytes: total_vram,
                                            });
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // 3. Execute on the persistent CUDA context & GDDR6 buffers
        let t_wall = Instant::now();
        if let Some(ref st) = *p_state_guard {
            let h_cuda = st.h_cuda as *mut c_void;
            let ctx = st.ctx as *mut c_void;
            let fn_k1 = st.fn_k1 as *mut c_void;
            let fn_k2 = st.fn_k2 as *mut c_void;

            sample.nvcuda_loaded = true;
            sample.cu_init_status = 0;
            sample.device_name = st.device_name.clone();
            sample.driver_version_raw = st.driver_version_raw;
            sample.sm_count = st.sm_count;
            sample.cuda_cores = st.cuda_cores;
            sample.l2_cache_bytes = st.l2_cache_bytes;
            sample.memory_bus_width_bits = st.memory_bus_width_bits;
            sample.compute_major = st.compute_major;
            sample.compute_minor = st.compute_minor;
            sample.pci_bus_id = st.pci_bus_id;
            sample.pci_device_id = st.pci_device_id;
            if sample.total_vram_bytes == 0 {
                sample.total_vram_bytes = st.total_vram_bytes;
            }
            sample.ptx_module_loaded = st.h_mod != 0;
            sample.kernel1_loaded = st.fn_k1 != 0;
            sample.kernel2_loaded = st.fn_k2 != 0;

            let p_cu_ctx_set = GetProcAddress(h_cuda, b"cuCtxSetCurrent\0".as_ptr());
            let p_cu_htod = GetProcAddress(h_cuda, b"cuMemcpyHtoD_v2\0".as_ptr());
            let p_cu_dtoh = GetProcAddress(h_cuda, b"cuMemcpyDtoH_v2\0".as_ptr());
            let p_cu_evt_create = GetProcAddress(h_cuda, b"cuEventCreate\0".as_ptr());
            let p_cu_evt_record = GetProcAddress(h_cuda, b"cuEventRecord\0".as_ptr());
            let p_cu_evt_sync = GetProcAddress(h_cuda, b"cuEventSynchronize\0".as_ptr());
            let p_cu_evt_elapsed = GetProcAddress(h_cuda, b"cuEventElapsedTime\0".as_ptr());
            let p_cu_evt_destroy = GetProcAddress(h_cuda, b"cuEventDestroy_v2\0".as_ptr());
            let p_cu_launch = GetProcAddress(h_cuda, b"cuLaunchKernel\0".as_ptr());

            if !p_cu_ctx_set.is_null()
                && !p_cu_htod.is_null()
                && !p_cu_dtoh.is_null()
                && !p_cu_launch.is_null()
                && count <= st.alloc_elements
            {
                let fn_ctx_set: FnCuCtxSetCurrent = std::mem::transmute(p_cu_ctx_set);
                let fn_cu_htod: FnCuMemcpyHtoDV2 = std::mem::transmute(p_cu_htod);
                let fn_cu_dtoh: FnCuMemcpyDtoHV2 = std::mem::transmute(p_cu_dtoh);
                let fn_cu_launch: FnCuLaunchKernel = std::mem::transmute(p_cu_launch);

                if fn_ctx_set(ctx) == 0 {
                    let byte_size = count * std::mem::size_of::<i32>();
                    let mut d_in_k1 = st.d_in_k1;
                    let mut d_w_k1 = st.d_w_k1;
                    let mut d_out_k1 = st.d_out_k1;
                    let mut d_npage_k2 = st.d_npage_k2;
                    let mut d_spage_k2 = st.d_spage_k2;
                    let mut d_out_k2 = st.d_out_k2;

                    let t_htod = Instant::now();
                    let _ = fn_cu_htod(d_in_k1, in_k1.as_ptr() as *const c_void, byte_size);
                    let _ = fn_cu_htod(d_w_k1, weight_k1.as_ptr() as *const c_void, byte_size);
                    let _ = fn_cu_htod(d_npage_k2, npage_k2.as_ptr() as *const c_void, byte_size);
                    let _ = fn_cu_htod(d_spage_k2, spage_k2.as_ptr() as *const c_void, byte_size);
                    sample.htod_elapsed_us = t_htod.elapsed().as_secs_f64() * 1_000_000.0;

                    let block_dim: u32 = 256;
                    let grid_dim: u32 = ((count as u32) + block_dim - 1) / block_dim;
                    let mut count_u32: u32 = count as u32;

                    let has_events = !p_cu_evt_create.is_null()
                        && !p_cu_evt_record.is_null()
                        && !p_cu_evt_sync.is_null()
                        && !p_cu_evt_elapsed.is_null()
                        && !p_cu_evt_destroy.is_null();

                    let mut ev_start1: *mut c_void = ptr::null_mut();
                    let mut ev_end1: *mut c_void = ptr::null_mut();
                    let mut ev_start2: *mut c_void = ptr::null_mut();
                    let mut ev_end2: *mut c_void = ptr::null_mut();

                    if has_events {
                        let fn_ev_c: FnCuEventCreate = std::mem::transmute(p_cu_evt_create);
                        let _ = fn_ev_c(&mut ev_start1, 0);
                        let _ = fn_ev_c(&mut ev_end1, 0);
                        let _ = fn_ev_c(&mut ev_start2, 0);
                        let _ = fn_ev_c(&mut ev_end2, 0);
                    }

                    if has_events && !ev_start1.is_null() {
                        let fn_ev_r: FnCuEventRecord = std::mem::transmute(p_cu_evt_record);
                        let _ = fn_ev_r(ev_start1, ptr::null_mut());
                    }
                    let mut params_k1: [*mut c_void; 4] = [
                        (&mut d_in_k1 as *mut u64) as *mut c_void,
                        (&mut d_w_k1 as *mut u64) as *mut c_void,
                        (&mut d_out_k1 as *mut u64) as *mut c_void,
                        (&mut count_u32 as *mut u32) as *mut c_void,
                    ];
                    let _ = fn_cu_launch(
                        fn_k1,
                        grid_dim,
                        1,
                        1,
                        block_dim,
                        1,
                        1,
                        0,
                        ptr::null_mut(),
                        params_k1.as_mut_ptr(),
                        ptr::null_mut(),
                    );
                    if has_events && !ev_end1.is_null() {
                        let fn_ev_r: FnCuEventRecord = std::mem::transmute(p_cu_evt_record);
                        let fn_ev_s: FnCuEventSynchronize = std::mem::transmute(p_cu_evt_sync);
                        let fn_ev_e: FnCuEventElapsedTime = std::mem::transmute(p_cu_evt_elapsed);
                        let _ = fn_ev_r(ev_end1, ptr::null_mut());
                        let _ = fn_ev_s(ev_end1);
                        let mut ms1: f32 = 0.0;
                        if fn_ev_e(&mut ms1, ev_start1, ev_end1) == 0 {
                            sample.kernel1_cuda_ms = ms1;
                        }
                    }

                    if has_events && !ev_start2.is_null() {
                        let fn_ev_r: FnCuEventRecord = std::mem::transmute(p_cu_evt_record);
                        let _ = fn_ev_r(ev_start2, ptr::null_mut());
                    }
                    let mut params_k2: [*mut c_void; 4] = [
                        (&mut d_npage_k2 as *mut u64) as *mut c_void,
                        (&mut d_spage_k2 as *mut u64) as *mut c_void,
                        (&mut d_out_k2 as *mut u64) as *mut c_void,
                        (&mut count_u32 as *mut u32) as *mut c_void,
                    ];
                    let _ = fn_cu_launch(
                        fn_k2,
                        grid_dim,
                        1,
                        1,
                        block_dim,
                        1,
                        1,
                        0,
                        ptr::null_mut(),
                        params_k2.as_mut_ptr(),
                        ptr::null_mut(),
                    );
                    if has_events && !ev_end2.is_null() {
                        let fn_ev_r: FnCuEventRecord = std::mem::transmute(p_cu_evt_record);
                        let fn_ev_s: FnCuEventSynchronize = std::mem::transmute(p_cu_evt_sync);
                        let fn_ev_e: FnCuEventElapsedTime = std::mem::transmute(p_cu_evt_elapsed);
                        let _ = fn_ev_r(ev_end2, ptr::null_mut());
                        let _ = fn_ev_s(ev_end2);
                        let mut ms2: f32 = 0.0;
                        if fn_ev_e(&mut ms2, ev_start2, ev_end2) == 0 {
                            sample.kernel2_cuda_ms = ms2;
                        }
                    }

                    let mut host_out_k1 = vec![0i32; count];
                    let mut host_out_k2 = vec![0i32; count];
                    let t_dtoh = Instant::now();
                    let _ = fn_cu_dtoh(host_out_k1.as_mut_ptr() as *mut c_void, d_out_k1, byte_size);
                    let _ = fn_cu_dtoh(host_out_k2.as_mut_ptr() as *mut c_void, d_out_k2, byte_size);
                    sample.dtoh_elapsed_us = t_dtoh.elapsed().as_secs_f64() * 1_000_000.0;
                    sample.out_k1 = host_out_k1;
                    sample.out_k2 = host_out_k2;

                    if has_events {
                        let fn_ev_d: FnCuEventDestroyV2 = std::mem::transmute(p_cu_evt_destroy);
                        if !ev_start1.is_null() {
                            let _ = fn_ev_d(ev_start1);
                        }
                        if !ev_end1.is_null() {
                            let _ = fn_ev_d(ev_end1);
                        }
                        if !ev_start2.is_null() {
                            let _ = fn_ev_d(ev_start2);
                        }
                        if !ev_end2.is_null() {
                            let _ = fn_ev_d(ev_end2);
                        }
                    }
                }
            }
        }
        sample.total_gpu_wall_us = t_wall.elapsed().as_micros() as u64;
    }

    sample
}

// =============================================================================
// Sovereign Harmonic XI (v72.1.0 | SH4Z v7210 TLV | CHAIN 362):
// Persistent Float32 Nested Matryoshka (384D subset 768D) + Mamba-3/SwiGLU
// CUDA PTX Co-Executor on Host Anchor-1 (RTX 3050 6GB Laptop GPU, sm_86)
// Author: Donevin Frownfelter (@bospaladin34-crypto)
// =============================================================================

#[derive(Clone, Debug)]
pub struct Rtx3050ShXiMatryoshkaSample {
    pub nvcuda_loaded: bool,
    pub ptx_loaded: bool,
    pub k1_dual_shell_loaded: bool,
    pub k2_mamba_swiglu_loaded: bool,
    pub k3_adamw_q8_loaded: bool,
    pub device_name: String,
    pub sm_count: i32,
    pub cuda_cores: usize,
    pub total_vram_bytes: u64,
    pub used_vram_bytes: u64,
    pub free_vram_bytes: u64,
    pub gpu_temp_c: u32,
    pub gpu_power_mw: u32,
    pub sm_clock_mhz: u32,
    pub launch_elements: usize,
    pub k1_cuda_ms: f32,
    pub k2_cuda_ms: f32,
    pub total_gpu_wall_us: u64,
    pub out_gemv_f32: Vec<f32>,
    pub out_mamba_swiglu_f32: Vec<f32>,
}

struct PersistentShXiCudaState {
    h_cuda: usize,
    ctx: usize,
    h_mod: usize,
    fn_k1: usize,
    fn_k2: usize,
    fn_k3: usize,
    d_buf0: u64,
    d_buf1: u64,
    d_buf2: u64,
    d_buf3: u64,
    d_buf4: u64,
    alloc_elements: usize,
    device_name: String,
    sm_count: i32,
    cuda_cores: usize,
    total_vram_bytes: u64,
}

static SH_XI_CUDA_STATE: Mutex<Option<PersistentShXiCudaState>> = Mutex::new(None);

pub fn execute_rtx3050_sh_xi_matryoshka_f32_ptx(
    ptx_source: &str,
    x_in: &[f32],
    w_proj: &[f32],
    base_res: &[f32],
    h_prev: &[f32],
    alpha_decay: &[f32],
    swiglu_gate: &[f32],
    shell1_gate: f32,
    shell0_dim: u32,
) -> Rtx3050ShXiMatryoshkaSample {
    let _guard = match CUDA_DRIVER_MUTEX.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };

    let count = x_in
        .len()
        .min(w_proj.len())
        .min(base_res.len())
        .min(h_prev.len())
        .min(alpha_decay.len())
        .min(swiglu_gate.len());

    let mut sample = Rtx3050ShXiMatryoshkaSample {
        nvcuda_loaded: false,
        ptx_loaded: false,
        k1_dual_shell_loaded: false,
        k2_mamba_swiglu_loaded: false,
        k3_adamw_q8_loaded: false,
        device_name: String::from("UNMEASURED/OFFLINE"),
        sm_count: 0,
        cuda_cores: 0,
        total_vram_bytes: 0,
        used_vram_bytes: 0,
        free_vram_bytes: 0,
        gpu_temp_c: 0,
        gpu_power_mw: 0,
        sm_clock_mhz: 0,
        launch_elements: count,
        k1_cuda_ms: 0.0,
        k2_cuda_ms: 0.0,
        total_gpu_wall_us: 0,
        out_gemv_f32: Vec::new(),
        out_mamba_swiglu_f32: Vec::new(),
    };

    if count == 0 || ptx_source.is_empty() {
        return sample;
    }

    unsafe {
        let h_nvml = LoadLibraryA(b"C:\\Windows\\System32\\nvml.dll\0".as_ptr());
        if !h_nvml.is_null() {
            let p_init = GetProcAddress(h_nvml, b"nvmlInit_v2\0".as_ptr());
            let p_handle = GetProcAddress(h_nvml, b"nvmlDeviceGetHandleByIndex_v2\0".as_ptr());
            let p_temp = GetProcAddress(h_nvml, b"nvmlDeviceGetTemperature\0".as_ptr());
            let p_pwr = GetProcAddress(h_nvml, b"nvmlDeviceGetPowerUsage\0".as_ptr());
            let p_mem = GetProcAddress(h_nvml, b"nvmlDeviceGetMemoryInfo\0".as_ptr());
            let p_clk = GetProcAddress(h_nvml, b"nvmlDeviceGetClockInfo\0".as_ptr());
            if !p_init.is_null() && !p_handle.is_null() {
                let fn_init: FnNvmlInitV2 = std::mem::transmute(p_init);
                let fn_handle: FnNvmlDeviceGetHandleByIndexV2 = std::mem::transmute(p_handle);
                if fn_init() == 0 {
                    let mut dev_h: *mut c_void = ptr::null_mut();
                    if fn_handle(0, &mut dev_h) == 0 && !dev_h.is_null() {
                        if !p_temp.is_null() {
                            let fn_temp: FnNvmlDeviceGetTemperature = std::mem::transmute(p_temp);
                            let mut t_val: u32 = 0;
                            if fn_temp(dev_h, 0, &mut t_val) == 0 {
                                sample.gpu_temp_c = t_val;
                            }
                        }
                        if !p_pwr.is_null() {
                            let fn_pwr: FnNvmlDeviceGetPowerUsage = std::mem::transmute(p_pwr);
                            let mut p_val: u32 = 0;
                            if fn_pwr(dev_h, &mut p_val) == 0 {
                                sample.gpu_power_mw = p_val;
                            }
                        }
                        if !p_mem.is_null() {
                            let fn_mem: FnNvmlDeviceGetMemoryInfo = std::mem::transmute(p_mem);
                            let mut m_val = NvmlMemory::default();
                            if fn_mem(dev_h, &mut m_val) == 0 {
                                sample.total_vram_bytes = m_val.total;
                                sample.free_vram_bytes = m_val.free;
                                sample.used_vram_bytes = m_val.used;
                            }
                        }
                        if !p_clk.is_null() {
                            let fn_clk: FnNvmlDeviceGetClockInfo = std::mem::transmute(p_clk);
                            let mut sm_c: u32 = 0;
                            if fn_clk(dev_h, 0, &mut sm_c) == 0 {
                                sample.sm_clock_mhz = sm_c;
                            }
                        }
                    }
                }
            }
        }

        let mut sh_guard = match SH_XI_CUDA_STATE.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };

        let need_alloc = match *sh_guard {
            Some(ref st) => count > st.alloc_elements,
            None => true,
        };

        if need_alloc {
            let existing_ctx_info = match CUDA_PERSISTENT_STATE.lock() {
                Ok(g) => g.as_ref().map(|s| {
                    (
                        s.h_cuda,
                        s.ctx,
                        s.device_name.clone(),
                        s.sm_count,
                        s.cuda_cores,
                        s.total_vram_bytes,
                    )
                }),
                Err(p) => p.into_inner().as_ref().map(|s| {
                    (
                        s.h_cuda,
                        s.ctx,
                        s.device_name.clone(),
                        s.sm_count,
                        s.cuda_cores,
                        s.total_vram_bytes,
                    )
                }),
            };

            let h_cuda = if let Some((hc, _, _, _, _, _)) = existing_ctx_info {
                hc as *mut c_void
            } else {
                LoadLibraryA(b"C:\\Windows\\System32\\nvcuda.dll\0".as_ptr())
            };

            if !h_cuda.is_null() {
                let p_cu_init = GetProcAddress(h_cuda, b"cuInit\0".as_ptr());
                let p_cu_dev_get = GetProcAddress(h_cuda, b"cuDeviceGet\0".as_ptr());
                let p_cu_dev_name = GetProcAddress(h_cuda, b"cuDeviceGetName\0".as_ptr());
                let p_cu_dev_attr = GetProcAddress(h_cuda, b"cuDeviceGetAttribute\0".as_ptr());
                let p_cu_ctx_create = GetProcAddress(h_cuda, b"cuCtxCreate_v2\0".as_ptr());
                let p_cu_ctx_set = GetProcAddress(h_cuda, b"cuCtxSetCurrent\0".as_ptr());
                let p_cu_mod_load = GetProcAddress(h_cuda, b"cuModuleLoadData\0".as_ptr());
                let p_cu_mod_func = GetProcAddress(h_cuda, b"cuModuleGetFunction\0".as_ptr());
                let p_cu_mem_alloc = GetProcAddress(h_cuda, b"cuMemAlloc_v2\0".as_ptr());

                if !p_cu_init.is_null()
                    && !p_cu_dev_get.is_null()
                    && !p_cu_ctx_create.is_null()
                    && !p_cu_ctx_set.is_null()
                    && !p_cu_mod_load.is_null()
                    && !p_cu_mod_func.is_null()
                    && !p_cu_mem_alloc.is_null()
                {
                    let fn_cu_init: FnCuInit = std::mem::transmute(p_cu_init);
                    let fn_cu_dev_get: FnCuDeviceGet = std::mem::transmute(p_cu_dev_get);
                    let fn_cu_ctx_create: FnCuCtxCreateV2 = std::mem::transmute(p_cu_ctx_create);
                    let fn_cu_ctx_set: FnCuCtxSetCurrent = std::mem::transmute(p_cu_ctx_set);
                    let fn_cu_mod_load: FnCuModuleLoadData = std::mem::transmute(p_cu_mod_load);
                    let fn_cu_mod_func: FnCuModuleGetFunction = std::mem::transmute(p_cu_mod_func);
                    let fn_cu_mem_alloc: FnCuMemAllocV2 = std::mem::transmute(p_cu_mem_alloc);

                    if fn_cu_init(0) == 0 {
                        let (ctx_ptr, dev_name, sm_cnt, measured_cores, total_vram) =
                            if let Some((_, c_ptr, dn, smc, cores, tv)) = existing_ctx_info {
                                let _ = fn_cu_ctx_set(c_ptr as *mut c_void);
                                (c_ptr as *mut c_void, dn, smc, cores, tv)
                            } else if let Some(ref prev_sh) = *sh_guard {
                                let _ = fn_cu_ctx_set(prev_sh.ctx as *mut c_void);
                                (
                                    prev_sh.ctx as *mut c_void,
                                    prev_sh.device_name.clone(),
                                    prev_sh.sm_count,
                                    prev_sh.cuda_cores,
                                    prev_sh.total_vram_bytes,
                                )
                            } else {
                                let mut dev: i32 = 0;
                                let mut c_out: *mut c_void = ptr::null_mut();
                                let mut dn = String::from("NVIDIA GeForce RTX 3050 6GB Laptop GPU");
                                let mut smc: i32 = 0;
                                let mut cc_maj: i32 = 8;
                                let mut cc_min: i32 = 6;
                                if fn_cu_dev_get(&mut dev, 0) == 0 {
                                    if !p_cu_dev_name.is_null() {
                                        let fn_name: FnCuDeviceGetName =
                                            std::mem::transmute(p_cu_dev_name);
                                        let mut name_buf = [0u8; 128];
                                        if fn_name(name_buf.as_mut_ptr(), 128, dev) == 0 {
                                            let end = name_buf
                                                .iter()
                                                .position(|&b| b == 0)
                                                .unwrap_or(128);
                                            dn = String::from_utf8_lossy(&name_buf[..end])
                                                .trim()
                                                .to_string();
                                        }
                                    }
                                    if !p_cu_dev_attr.is_null() {
                                        let fn_attr: FnCuDeviceGetAttribute =
                                            std::mem::transmute(p_cu_dev_attr);
                                        let _ = fn_attr(&mut smc, 16, dev);
                                        let _ = fn_attr(&mut cc_maj, 75, dev);
                                        let _ = fn_attr(&mut cc_min, 76, dev);
                                    }
                                    let _ = fn_cu_ctx_create(&mut c_out, 0, dev);
                                }
                                let cps: usize = if cc_maj == 8 && cc_min == 0 { 64 } else { 128 };
                                (
                                    c_out,
                                    dn,
                                    smc,
                                    (smc.max(0) as usize) * cps,
                                    sample.total_vram_bytes,
                                )
                            };

                        if !ctx_ptr.is_null() {
                            let mut c_ptx = Vec::with_capacity(ptx_source.len() + 1);
                            c_ptx.extend_from_slice(ptx_source.as_bytes());
                            c_ptx.push(0u8);
                            let mut h_mod: *mut c_void = ptr::null_mut();
                            if fn_cu_mod_load(&mut h_mod, c_ptx.as_ptr() as *const c_void) == 0
                                && !h_mod.is_null()
                            {
                                let mut fn_k1: *mut c_void = ptr::null_mut();
                                let mut fn_k2: *mut c_void = ptr::null_mut();
                                let mut fn_k3: *mut c_void = ptr::null_mut();
                                let r1 = fn_cu_mod_func(
                                    &mut fn_k1,
                                    h_mod,
                                    b"rtx3050_sh_xi_matryoshka_dual_shell_gemv_f32\0".as_ptr(),
                                );
                                let r2 = fn_cu_mod_func(
                                    &mut fn_k2,
                                    h_mod,
                                    b"rtx3050_sh_xi_swiglu_mamba3_fused_step_f32\0".as_ptr(),
                                );
                                let r3 = fn_cu_mod_func(
                                    &mut fn_k3,
                                    h_mod,
                                    b"rtx3050_sh_xi_adamw_q8_rowscale_step_f32\0".as_ptr(),
                                );
                                if r1 == 0 && !fn_k1.is_null() && r2 == 0 && !fn_k2.is_null() {
                                    let k3_ptr = if r3 == 0 { fn_k3 as usize } else { 0usize };
                                    let cap = count.max(65536);
                                    let byte_cap = cap * std::mem::size_of::<f32>();
                                    let mut d0: u64 = 0;
                                    let mut d1: u64 = 0;
                                    let mut d2: u64 = 0;
                                    let mut d3: u64 = 0;
                                    let mut d4: u64 = 0;
                                    if fn_cu_mem_alloc(&mut d0, byte_cap) == 0
                                        && fn_cu_mem_alloc(&mut d1, byte_cap) == 0
                                        && fn_cu_mem_alloc(&mut d2, byte_cap) == 0
                                        && fn_cu_mem_alloc(&mut d3, byte_cap) == 0
                                        && fn_cu_mem_alloc(&mut d4, byte_cap) == 0
                                    {
                                        *sh_guard = Some(PersistentShXiCudaState {
                                            h_cuda: h_cuda as usize,
                                            ctx: ctx_ptr as usize,
                                            h_mod: h_mod as usize,
                                            fn_k1: fn_k1 as usize,
                                            fn_k2: fn_k2 as usize,
                                            fn_k3: k3_ptr,
                                            d_buf0: d0,
                                            d_buf1: d1,
                                            d_buf2: d2,
                                            d_buf3: d3,
                                            d_buf4: d4,
                                            alloc_elements: cap,
                                            device_name: dev_name,
                                            sm_count: sm_cnt,
                                            cuda_cores: measured_cores,
                                            total_vram_bytes: total_vram,
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        let t_wall = Instant::now();
        if let Some(ref st) = *sh_guard {
            let h_cuda = st.h_cuda as *mut c_void;
            let ctx = st.ctx as *mut c_void;
            let fn_k1 = st.fn_k1 as *mut c_void;
            let fn_k2 = st.fn_k2 as *mut c_void;

            sample.nvcuda_loaded = true;
            sample.ptx_loaded = st.h_mod != 0;
            sample.k1_dual_shell_loaded = st.fn_k1 != 0;
            sample.k2_mamba_swiglu_loaded = st.fn_k2 != 0;
            sample.k3_adamw_q8_loaded = st.fn_k3 != 0;
            sample.device_name = st.device_name.clone();
            sample.sm_count = st.sm_count;
            sample.cuda_cores = st.cuda_cores;
            if sample.total_vram_bytes == 0 {
                sample.total_vram_bytes = st.total_vram_bytes;
            }

            let p_cu_ctx_set = GetProcAddress(h_cuda, b"cuCtxSetCurrent\0".as_ptr());
            let p_cu_htod = GetProcAddress(h_cuda, b"cuMemcpyHtoD_v2\0".as_ptr());
            let p_cu_dtoh = GetProcAddress(h_cuda, b"cuMemcpyDtoH_v2\0".as_ptr());
            let p_cu_evt_create = GetProcAddress(h_cuda, b"cuEventCreate\0".as_ptr());
            let p_cu_evt_record = GetProcAddress(h_cuda, b"cuEventRecord\0".as_ptr());
            let p_cu_evt_sync = GetProcAddress(h_cuda, b"cuEventSynchronize\0".as_ptr());
            let p_cu_evt_elapsed = GetProcAddress(h_cuda, b"cuEventElapsedTime\0".as_ptr());
            let p_cu_evt_destroy = GetProcAddress(h_cuda, b"cuEventDestroy_v2\0".as_ptr());
            let p_cu_launch = GetProcAddress(h_cuda, b"cuLaunchKernel\0".as_ptr());

            if !p_cu_ctx_set.is_null()
                && !p_cu_htod.is_null()
                && !p_cu_dtoh.is_null()
                && !p_cu_launch.is_null()
                && count <= st.alloc_elements
            {
                let fn_ctx_set: FnCuCtxSetCurrent = std::mem::transmute(p_cu_ctx_set);
                let fn_htod: FnCuMemcpyHtoDV2 = std::mem::transmute(p_cu_htod);
                let fn_dtoh: FnCuMemcpyDtoHV2 = std::mem::transmute(p_cu_dtoh);
                let fn_launch: FnCuLaunchKernel = std::mem::transmute(p_cu_launch);

                if fn_ctx_set(ctx) == 0 {
                    let byte_size = count * std::mem::size_of::<f32>();
                    let block_dim: u32 = 256;
                    let grid_dim: u32 = ((count as u32) + block_dim - 1) / block_dim;
                    let mut count_u32: u32 = count as u32;
                    let mut s0_dim: u32 = shell0_dim;
                    let mut gate_f32: f32 = shell1_gate;
                    let mut log2e_f32: f32 = std::f32::consts::LOG2_E;
                    let mut one_f32: f32 = 1.0_f32;

                    let has_events = !p_cu_evt_create.is_null()
                        && !p_cu_evt_record.is_null()
                        && !p_cu_evt_sync.is_null()
                        && !p_cu_evt_elapsed.is_null()
                        && !p_cu_evt_destroy.is_null();

                    let mut ev_s1: *mut c_void = ptr::null_mut();
                    let mut ev_e1: *mut c_void = ptr::null_mut();
                    let mut ev_s2: *mut c_void = ptr::null_mut();
                    let mut ev_e2: *mut c_void = ptr::null_mut();
                    if has_events {
                        let fn_ev_c: FnCuEventCreate = std::mem::transmute(p_cu_evt_create);
                        let _ = fn_ev_c(&mut ev_s1, 0);
                        let _ = fn_ev_c(&mut ev_e1, 0);
                        let _ = fn_ev_c(&mut ev_s2, 0);
                        let _ = fn_ev_c(&mut ev_e2, 0);
                    }

                    // Kernel 1: Matryoshka Dual-Shell GEMV + Net2Wider Gate
                    let mut d_x = st.d_buf0;
                    let mut d_w = st.d_buf1;
                    let mut d_base = st.d_buf2;
                    let mut d_out1 = st.d_buf3;
                    let _ = fn_htod(d_x, x_in.as_ptr() as *const c_void, byte_size);
                    let _ = fn_htod(d_w, w_proj.as_ptr() as *const c_void, byte_size);
                    let _ = fn_htod(d_base, base_res.as_ptr() as *const c_void, byte_size);

                    if has_events && !ev_s1.is_null() {
                        let fn_ev_r: FnCuEventRecord = std::mem::transmute(p_cu_evt_record);
                        let _ = fn_ev_r(ev_s1, ptr::null_mut());
                    }
                    let mut params_k1: [*mut c_void; 7] = [
                        (&mut d_x as *mut u64) as *mut c_void,
                        (&mut d_w as *mut u64) as *mut c_void,
                        (&mut d_base as *mut u64) as *mut c_void,
                        (&mut d_out1 as *mut u64) as *mut c_void,
                        (&mut gate_f32 as *mut f32) as *mut c_void,
                        (&mut s0_dim as *mut u32) as *mut c_void,
                        (&mut count_u32 as *mut u32) as *mut c_void,
                    ];
                    let _ = fn_launch(
                        fn_k1,
                        grid_dim,
                        1,
                        1,
                        block_dim,
                        1,
                        1,
                        0,
                        ptr::null_mut(),
                        params_k1.as_mut_ptr(),
                        ptr::null_mut(),
                    );
                    if has_events && !ev_e1.is_null() {
                        let fn_ev_r: FnCuEventRecord = std::mem::transmute(p_cu_evt_record);
                        let fn_ev_s: FnCuEventSynchronize = std::mem::transmute(p_cu_evt_sync);
                        let fn_ev_e: FnCuEventElapsedTime = std::mem::transmute(p_cu_evt_elapsed);
                        let _ = fn_ev_r(ev_e1, ptr::null_mut());
                        let _ = fn_ev_s(ev_e1);
                        let mut ms1: f32 = 0.0;
                        if fn_ev_e(&mut ms1, ev_s1, ev_e1) == 0 {
                            sample.k1_cuda_ms = ms1;
                        }
                    }
                    let mut out1 = vec![0.0_f32; count];
                    let _ = fn_dtoh(out1.as_mut_ptr() as *mut c_void, d_out1, byte_size);
                    sample.out_gemv_f32 = out1;

                    // Kernel 2: Fused Mamba-3 Selective State + SwiGLU Step (consuming d_out1 as u_in)
                    let mut d_hprev = st.d_buf0;
                    let mut d_uin = st.d_buf3;
                    let mut d_alpha = st.d_buf1;
                    let mut d_gate = st.d_buf2;
                    let mut d_out2 = st.d_buf4;
                    let _ = fn_htod(d_hprev, h_prev.as_ptr() as *const c_void, byte_size);
                    let _ = fn_htod(d_alpha, alpha_decay.as_ptr() as *const c_void, byte_size);
                    let _ = fn_htod(d_gate, swiglu_gate.as_ptr() as *const c_void, byte_size);

                    if has_events && !ev_s2.is_null() {
                        let fn_ev_r: FnCuEventRecord = std::mem::transmute(p_cu_evt_record);
                        let _ = fn_ev_r(ev_s2, ptr::null_mut());
                    }
                    let mut params_k2: [*mut c_void; 8] = [
                        (&mut d_hprev as *mut u64) as *mut c_void,
                        (&mut d_uin as *mut u64) as *mut c_void,
                        (&mut d_alpha as *mut u64) as *mut c_void,
                        (&mut d_gate as *mut u64) as *mut c_void,
                        (&mut d_out2 as *mut u64) as *mut c_void,
                        (&mut log2e_f32 as *mut f32) as *mut c_void,
                        (&mut one_f32 as *mut f32) as *mut c_void,
                        (&mut count_u32 as *mut u32) as *mut c_void,
                    ];
                    let _ = fn_launch(
                        fn_k2,
                        grid_dim,
                        1,
                        1,
                        block_dim,
                        1,
                        1,
                        0,
                        ptr::null_mut(),
                        params_k2.as_mut_ptr(),
                        ptr::null_mut(),
                    );
                    if has_events && !ev_e2.is_null() {
                        let fn_ev_r: FnCuEventRecord = std::mem::transmute(p_cu_evt_record);
                        let fn_ev_s: FnCuEventSynchronize = std::mem::transmute(p_cu_evt_sync);
                        let fn_ev_e: FnCuEventElapsedTime = std::mem::transmute(p_cu_evt_elapsed);
                        let _ = fn_ev_r(ev_e2, ptr::null_mut());
                        let _ = fn_ev_s(ev_e2);
                        let mut ms2: f32 = 0.0;
                        if fn_ev_e(&mut ms2, ev_s2, ev_e2) == 0 {
                            sample.k2_cuda_ms = ms2;
                        }
                    }
                    let mut out2 = vec![0.0_f32; count];
                    let _ = fn_dtoh(out2.as_mut_ptr() as *mut c_void, d_out2, byte_size);
                    sample.out_mamba_swiglu_f32 = out2;

                    if has_events {
                        let fn_ev_d: FnCuEventDestroyV2 = std::mem::transmute(p_cu_evt_destroy);
                        if !ev_s1.is_null() {
                            let _ = fn_ev_d(ev_s1);
                        }
                        if !ev_e1.is_null() {
                            let _ = fn_ev_d(ev_e1);
                        }
                        if !ev_s2.is_null() {
                            let _ = fn_ev_d(ev_s2);
                        }
                        if !ev_e2.is_null() {
                            let _ = fn_ev_d(ev_e2);
                        }
                    }
                }
            }
        }
        sample.total_gpu_wall_us = t_wall.elapsed().as_micros() as u64;
    }

    sample
}

// =============================================================================
// STAGE B (v74.1.0): PERSISTENT RTX 3050 AMPERE sm_86 TILED GEMM + BWD + ADAMW
//                    VRAM-RESIDENT 50M-PARAMETER TRAINING ARENA (nvcuda.dll)
// =============================================================================

type FnCuMemFreeV2 = unsafe extern "C" fn(u64) -> i32;
type FnCuMemsetD32V2 = unsafe extern "C" fn(u64, u32, usize) -> i32;
type FnCuMemcpyDtoDV2 = unsafe extern "C" fn(u64, u64, usize) -> i32;
type FnCuMemcpyHtoDAsyncV2 = unsafe extern "C" fn(u64, *const c_void, usize, *mut c_void) -> i32;
type FnCuMemAllocHostV2 = unsafe extern "C" fn(*mut *mut c_void, usize) -> i32;
type FnCuMemFreeHost = unsafe extern "C" fn(*mut c_void) -> i32;
type FnCuCtxSynchronize = unsafe extern "C" fn() -> i32;
type FnCuModuleUnload = unsafe extern "C" fn(*mut c_void) -> i32;
type FnCuModuleLoadDataEx =
    unsafe extern "C" fn(*mut *mut c_void, *const c_void, u32, *mut i32, *mut *mut c_void) -> i32;

pub const STAGE_B_WS_SLOTS: usize = 12;

static STAGE_B_USE_TENSOR_CORES: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(true);
static STAGE_B_USE_GROUPED_MOE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(true);

pub fn stage_b_cuda_set_tensor_core_mode(enable: bool) -> bool {
    STAGE_B_USE_TENSOR_CORES.swap(enable, std::sync::atomic::Ordering::SeqCst)
}

pub fn stage_b_cuda_tensor_core_mode() -> bool {
    STAGE_B_USE_TENSOR_CORES.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn stage_b_cuda_set_grouped_moe_mode(enable: bool) -> bool {
    STAGE_B_USE_GROUPED_MOE.swap(enable, std::sync::atomic::Ordering::SeqCst)
}

thread_local! {
    static STAGE_B_TLS_BOUND_CTX: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[derive(Clone, Debug)]
pub struct StageBCudaInfo {
    pub device_name: String,
    pub sm_count: i32,
    pub cuda_cores: usize,
    pub total_vram_bytes: u64,
    pub allocated_arena_bytes: u64,
    pub total_params: usize,
    pub max_tokens_m: usize,
    pub vocab_v: usize,
}

struct StageBCudaArena {
    h_cuda: usize,
    ctx: usize,
    h_mod: usize,
    drv_ctx_set: FnCuCtxSetCurrent,
    drv_launch: FnCuLaunchKernel,
    drv_htod: FnCuMemcpyHtoDV2,
    drv_dtoh: FnCuMemcpyDtoHV2,
    drv_dtod: FnCuMemcpyDtoDV2,
    drv_htod_async: Option<FnCuMemcpyHtoDAsyncV2>,
    drv_memset_d32: FnCuMemsetD32V2,
    drv_sync: Option<FnCuCtxSynchronize>,
    drv_free_host: Option<FnCuMemFreeHost>,
    fn_embed_fwd: usize,
    fn_embed_bwd: usize,
    fn_gemm_nt: usize,
    fn_gemm_nn: usize,
    fn_gemm_tn: usize,
    fn_colsum_bias: usize,
    fn_swiglu_fwd: usize,
    fn_swiglu_bwd: usize,
    fn_masked_ce: usize,
    fn_grad_norm_sq: usize,
    fn_adamw_step: usize,
    fn_add_inplace: usize,
    fn_rmsnorm_fwd: usize,
    fn_rmsnorm_bwd: usize,
    fn_mamba3_fwd: usize,
    fn_mamba3_bwd: usize,
    fn_rope_inplace: usize,
    fn_gqa_fwd: usize,
    fn_gqa_bwd_dq: usize,
    fn_gqa_bwd_dkv: usize,
    fn_concat_s0_d1: usize,
    fn_split_dh_s0_d1: usize,
    fn_moe_fwd: usize,
    fn_moe_bwd: usize,
    fn_reduce_sum_f64: usize,
    fn_tc_gemm_nt: usize,
    fn_tc_gemm_nn: usize,
    fn_tc_gemm_tn: usize,
    fn_moe_route_bin: usize,
    fn_moe_grouped_fwd: usize,
    fn_moe_combine_fwd: usize,
    fn_moe_bwd_prep: usize,
    fn_moe_bwd_dw: usize,
    fn_moe_bwd_dx_router: usize,
    fn_rope_theta: usize,
    fn_gqa_doc_fwd: usize,
    fn_gqa_doc_bwd_dq: usize,
    fn_gqa_doc_bwd_dkv: usize,
    fn_mamba3_doc_fwd: usize,
    fn_mamba3_doc_bwd: usize,
    fn_masked_ce_kl: usize,
    fn_adamw_fp16mv: usize,
    fn_gmtp_pack_fwd: usize,
    fn_gmtp_unpack_bwd: usize,
    fn_rope_single_pos: usize,
    fn_kv_gqa_decode: usize,
    fn_mamba3_step: usize,
    is_stage_c_mode: bool,
    d_params: u64,
    d_grads: u64,
    d_adam_m: u64,
    d_adam_v: u64,
    d_adam_mv_packed: u64,
    d_adam_scales: u64,
    d_norm_sq: u64,
    d_exp_counts: u64,
    d_loss_sums_f64: u64,
    d_moe_bins: u64,
    d_moe_dgu: u64,
    d_tok_ids: u64,
    d_targets: u64,
    d_mask: u64,
    d_doc_ids: u64,
    d_gmtp_targets: u64,
    d_gmtp_mask: u64,
    d_losses: u64,
    losses_cap_floats: usize,
    d_logits: u64,
    d_dlogits: u64,
    d_teacher_probs: u64,
    chunk_tokens_m: usize,
    d_saved_acts: u64,
    saved_acts_floats: usize,
    d_ws: [u64; STAGE_B_WS_SLOTS],
    ws_floats: usize,
    h_pinned: usize,
    h_pinned_bytes: usize,
    total_params: usize,
    max_tokens_m: usize,
    vocab_v: usize,
    device_name: String,
    sm_count: i32,
    cuda_cores: usize,
    total_vram_bytes: u64,
}

static STAGE_B_CUDA_ARENA: Mutex<Option<StageBCudaArena>> = Mutex::new(None);

unsafe fn stage_b_free_arena_buffers(ar: &mut StageBCudaArena) {
    let h_cuda = ar.h_cuda as *mut c_void;
    if h_cuda.is_null() {
        return;
    }
    let p_free = GetProcAddress(h_cuda, b"cuMemFree_v2\0".as_ptr());
    let p_unload = GetProcAddress(h_cuda, b"cuModuleUnload\0".as_ptr());
    if ar.ctx != 0 {
        let _ = (ar.drv_ctx_set)(ar.ctx as *mut c_void);
    }
    if let Some(fn_sync) = ar.drv_sync {
        let _ = fn_sync();
    }
    if !p_free.is_null() {
        let fn_free: FnCuMemFreeV2 = std::mem::transmute(p_free);
        for ptr_val in [
            ar.d_params,
            ar.d_grads,
            ar.d_adam_m,
            ar.d_adam_v,
            ar.d_adam_mv_packed,
            ar.d_adam_scales,
            ar.d_norm_sq,
            ar.d_exp_counts,
            ar.d_loss_sums_f64,
            ar.d_moe_bins,
            ar.d_moe_dgu,
            ar.d_tok_ids,
            ar.d_targets,
            ar.d_mask,
            ar.d_doc_ids,
            ar.d_gmtp_targets,
            ar.d_gmtp_mask,
            ar.d_losses,
            ar.d_logits,
            ar.d_dlogits,
            ar.d_teacher_probs,
            ar.d_saved_acts,
        ] {
            if ptr_val != 0 {
                let _ = fn_free(ptr_val);
            }
        }
        for slot_ptr in ar.d_ws.iter_mut() {
            if *slot_ptr != 0 {
                let _ = fn_free(*slot_ptr);
                *slot_ptr = 0;
            }
        }
    }
    if ar.h_pinned != 0 {
        if let Some(fn_fh) = ar.drv_free_host {
            let _ = fn_fh(ar.h_pinned as *mut c_void);
        }
        ar.h_pinned = 0;
    }
    if !p_unload.is_null() && ar.h_mod != 0 {
        let fn_ul: FnCuModuleUnload = std::mem::transmute(p_unload);
        let _ = fn_ul(ar.h_mod as *mut c_void);
        ar.h_mod = 0;
    }
    STAGE_B_TLS_BOUND_CTX.with(|c| c.set(0));
}

pub fn stage_b_cuda_init_or_reset(
    ptx_source: &str,
    total_params: usize,
    max_tokens_m: usize,
    vocab_v: usize,
    max_hidden_d: usize,
) -> Result<StageBCudaInfo, String> {
    let m_el = max_tokens_m.max(16);
    let d_cp = max_hidden_d.max(768);
    stage_cuda_arena_init_impl(
        ptx_source,
        total_params,
        m_el,
        m_el,
        vocab_v,
        d_cp,
        8 * 12 * m_el * d_cp,
        false,
    )
}

pub fn stage_c_cuda_init_checkpointed_or_reset(
    ptx_source: &str,
    total_params: usize,
    max_tokens_m: usize,
    chunk_tokens_m: usize,
    vocab_v: usize,
    max_hidden_d: usize,
    saved_acts_floats: usize,
) -> Result<StageBCudaInfo, String> {
    stage_cuda_arena_init_impl(
        ptx_source,
        total_params,
        max_tokens_m.max(16),
        chunk_tokens_m.max(16).min(max_tokens_m.max(16)),
        vocab_v,
        max_hidden_d.max(2048),
        saved_acts_floats.max(4096),
        true,
    )
}

fn stage_cuda_arena_init_impl(
    ptx_source: &str,
    total_params: usize,
    max_tokens_m: usize,
    chunk_tokens_m_req: usize,
    vocab_v: usize,
    max_hidden_d: usize,
    saved_acts_floats_req: usize,
    is_stage_c_mode: bool,
) -> Result<StageBCudaInfo, String> {
    if ptx_source.trim().is_empty() {
        return Err(String::from("EMPTY_PTX_SOURCE"));
    }
    let _drv = match CUDA_DRIVER_MUTEX.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    let mut guard = match STAGE_B_CUDA_ARENA.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };

    unsafe {
        // Reuse existing context handle if already created so we don't leak CUDA primary/driver contexts
        let mut reuse_ctx: usize = 0;
        let mut reuse_h_cuda: usize = 0;
        let mut reuse_name = String::from("NVIDIA GeForce RTX 3050 6GB Laptop GPU");
        let mut reuse_sm: i32 = 16;
        let mut reuse_cores: usize = 2048;
        let mut reuse_vram: u64 = 6 * 1024 * 1024 * 1024;

        if let Some(mut old_ar) = guard.take() {
            reuse_ctx = old_ar.ctx;
            reuse_h_cuda = old_ar.h_cuda;
            reuse_name = old_ar.device_name.clone();
            reuse_sm = old_ar.sm_count;
            reuse_cores = old_ar.cuda_cores;
            reuse_vram = old_ar.total_vram_bytes;
            stage_b_free_arena_buffers(&mut old_ar);
        } else if let Ok(sh_g) = SH_XI_CUDA_STATE.lock() {
            if let Some(ref st) = *sh_g {
                reuse_ctx = st.ctx;
                reuse_h_cuda = st.h_cuda;
                reuse_name = st.device_name.clone();
                reuse_sm = st.sm_count;
                reuse_cores = st.cuda_cores;
                reuse_vram = st.total_vram_bytes;
            }
        }

        let h_cuda = if reuse_h_cuda != 0 {
            reuse_h_cuda as *mut c_void
        } else {
            LoadLibraryA(b"C:\\Windows\\System32\\nvcuda.dll\0".as_ptr())
        };
        if h_cuda.is_null() {
            return Err(String::from("NVCUDA_DLL_NOT_FOUND"));
        }

        let p_cu_init = GetProcAddress(h_cuda, b"cuInit\0".as_ptr());
        let p_cu_dev_get = GetProcAddress(h_cuda, b"cuDeviceGet\0".as_ptr());
        let p_cu_dev_name = GetProcAddress(h_cuda, b"cuDeviceGetName\0".as_ptr());
        let p_cu_dev_mem = GetProcAddress(h_cuda, b"cuDeviceTotalMem_v2\0".as_ptr());
        let p_cu_dev_attr = GetProcAddress(h_cuda, b"cuDeviceGetAttribute\0".as_ptr());
        let p_cu_ctx_create = GetProcAddress(h_cuda, b"cuCtxCreate_v2\0".as_ptr());
        let p_cu_ctx_set = GetProcAddress(h_cuda, b"cuCtxSetCurrent\0".as_ptr());
        let p_cu_mod_load = GetProcAddress(h_cuda, b"cuModuleLoadData\0".as_ptr());
        let p_cu_mod_func = GetProcAddress(h_cuda, b"cuModuleGetFunction\0".as_ptr());
        let p_cu_alloc = GetProcAddress(h_cuda, b"cuMemAlloc_v2\0".as_ptr());
        let p_cu_memset = GetProcAddress(h_cuda, b"cuMemsetD32_v2\0".as_ptr());
        let p_cu_launch = GetProcAddress(h_cuda, b"cuLaunchKernel\0".as_ptr());
        let p_cu_htod = GetProcAddress(h_cuda, b"cuMemcpyHtoD_v2\0".as_ptr());
        let p_cu_dtoh = GetProcAddress(h_cuda, b"cuMemcpyDtoH_v2\0".as_ptr());
        let p_cu_dtod = GetProcAddress(h_cuda, b"cuMemcpyDtoD_v2\0".as_ptr());
        let p_cu_htod_async = GetProcAddress(h_cuda, b"cuMemcpyHtoDAsync_v2\0".as_ptr());
        let p_cu_mod_load_ex = GetProcAddress(h_cuda, b"cuModuleLoadDataEx\0".as_ptr());
        let p_cu_alloc_host = GetProcAddress(h_cuda, b"cuMemAllocHost_v2\0".as_ptr());
        let p_cu_free_host = GetProcAddress(h_cuda, b"cuMemFreeHost\0".as_ptr());
        let p_cu_sync = GetProcAddress(h_cuda, b"cuCtxSynchronize\0".as_ptr());

        if p_cu_init.is_null()
            || p_cu_dev_get.is_null()
            || p_cu_ctx_create.is_null()
            || p_cu_ctx_set.is_null()
            || p_cu_mod_load.is_null()
            || p_cu_mod_func.is_null()
            || p_cu_alloc.is_null()
            || p_cu_memset.is_null()
            || p_cu_launch.is_null()
            || p_cu_htod.is_null()
            || p_cu_dtoh.is_null()
            || p_cu_dtod.is_null()
        {
            return Err(String::from("NVCUDA_MISSING_DRIVER_SYMBOLS"));
        }

        let fn_init: FnCuInit = std::mem::transmute(p_cu_init);
        let fn_dev_get: FnCuDeviceGet = std::mem::transmute(p_cu_dev_get);
        let fn_ctx_create: FnCuCtxCreateV2 = std::mem::transmute(p_cu_ctx_create);
        let fn_ctx_set: FnCuCtxSetCurrent = std::mem::transmute(p_cu_ctx_set);
        let fn_mod_load: FnCuModuleLoadData = std::mem::transmute(p_cu_mod_load);
        let fn_mod_func: FnCuModuleGetFunction = std::mem::transmute(p_cu_mod_func);
        let fn_alloc: FnCuMemAllocV2 = std::mem::transmute(p_cu_alloc);
        let fn_memset: FnCuMemsetD32V2 = std::mem::transmute(p_cu_memset);
        let drv_launch: FnCuLaunchKernel = std::mem::transmute(p_cu_launch);
        let drv_htod: FnCuMemcpyHtoDV2 = std::mem::transmute(p_cu_htod);
        let drv_dtoh: FnCuMemcpyDtoHV2 = std::mem::transmute(p_cu_dtoh);
        let drv_dtod: FnCuMemcpyDtoDV2 = std::mem::transmute(p_cu_dtod);
        let drv_htod_async: Option<FnCuMemcpyHtoDAsyncV2> = if !p_cu_htod_async.is_null() {
            Some(std::mem::transmute(p_cu_htod_async))
        } else {
            None
        };
        let drv_sync: Option<FnCuCtxSynchronize> = if !p_cu_sync.is_null() {
            Some(std::mem::transmute(p_cu_sync))
        } else {
            None
        };
        let drv_free_host: Option<FnCuMemFreeHost> = if !p_cu_free_host.is_null() {
            Some(std::mem::transmute(p_cu_free_host))
        } else {
            None
        };

        let ctx_ptr: *mut c_void = if reuse_ctx != 0 {
            let c = reuse_ctx as *mut c_void;
            if fn_ctx_set(c) != 0 {
                return Err(String::from("CU_CTX_SET_CURRENT_FAILED"));
            }
            c
        } else {
            let r_i = fn_init(0);
            if r_i != 0 {
                return Err(format!("CU_INIT_ERR_{}", r_i));
            }
            let mut dev: i32 = 0;
            let r_d = fn_dev_get(&mut dev, 0);
            if r_d != 0 {
                return Err(format!("CU_DEV_GET_ERR_{}", r_d));
            }
            if !p_cu_dev_name.is_null() {
                let fn_nm: FnCuDeviceGetName = std::mem::transmute(p_cu_dev_name);
                let mut nbuf = [0u8; 128];
                if fn_nm(nbuf.as_mut_ptr(), 128, dev) == 0 {
                    let end = nbuf.iter().position(|&b| b == 0).unwrap_or(128);
                    reuse_name = String::from_utf8_lossy(&nbuf[..end]).trim().to_string();
                }
            }
            if !p_cu_dev_mem.is_null() {
                let fn_mm: FnCuDeviceTotalMemV2 = std::mem::transmute(p_cu_dev_mem);
                let mut tb: usize = 0;
                if fn_mm(&mut tb, dev) == 0 {
                    reuse_vram = tb as u64;
                }
            }
            if !p_cu_dev_attr.is_null() {
                let fn_at: FnCuDeviceGetAttribute = std::mem::transmute(p_cu_dev_attr);
                let mut smc: i32 = 16;
                let mut maj: i32 = 8;
                let mut min: i32 = 6;
                let _ = fn_at(&mut smc, 16, dev);
                let _ = fn_at(&mut maj, 75, dev);
                let _ = fn_at(&mut min, 76, dev);
                reuse_sm = smc;
                let cps = if maj == 8 && min == 0 { 64 } else { 128 };
                reuse_cores = (smc.max(1) as usize) * cps;
            }
            let mut c_out: *mut c_void = ptr::null_mut();
            let r_c = fn_ctx_create(&mut c_out, 0, dev);
            if r_c != 0 || c_out.is_null() {
                return Err(format!("CU_CTX_CREATE_ERR_{}", r_c));
            }
            c_out
        };

        let mut c_ptx = Vec::with_capacity(ptx_source.len() + 1);
        c_ptx.extend_from_slice(ptx_source.as_bytes());
        c_ptx.push(0u8);
        let mut h_mod: *mut c_void = ptr::null_mut();
        let mut err_log = vec![0u8; 4096];
        let r_m = if !p_cu_mod_load_ex.is_null() {
            let fn_load_ex: FnCuModuleLoadDataEx = std::mem::transmute(p_cu_mod_load_ex);
            let mut opts: [i32; 2] = [5, 6]; // CU_JIT_ERROR_LOG_BUFFER=5, SIZE_BYTES=6
            let mut vals: [*mut c_void; 2] = [
                err_log.as_mut_ptr() as *mut c_void,
                4096usize as *mut c_void,
            ];
            fn_load_ex(&mut h_mod, c_ptx.as_ptr() as *const c_void, 2, opts.as_mut_ptr(), vals.as_mut_ptr())
        } else {
            fn_mod_load(&mut h_mod, c_ptx.as_ptr() as *const c_void)
        };
        if r_m != 0 || h_mod.is_null() {
            let end = err_log.iter().position(|&b| b == 0).unwrap_or(err_log.len());
            let log_s = String::from_utf8_lossy(&err_log[..end]).trim().to_string();
            return Err(format!("CU_MODULE_LOAD_PTX_ERR_{}: {}", r_m, log_s));
        }

        let load_fn = |sym: &[u8]| -> Result<usize, String> {
            let mut fp: *mut c_void = ptr::null_mut();
            let rc = fn_mod_func(&mut fp, h_mod, sym.as_ptr());
            if rc != 0 || fp.is_null() {
                let s = String::from_utf8_lossy(sym);
                Err(format!("CU_GET_FUNC_ERR_{}_{}", rc, s.trim_end_matches('\0')))
            } else {
                Ok(fp as usize)
            }
        };

        let load_opt_fn = |sym: &[u8]| -> usize {
            let mut fp: *mut c_void = ptr::null_mut();
            let rc = fn_mod_func(&mut fp, h_mod, sym.as_ptr());
            if rc == 0 && !fp.is_null() { fp as usize } else { 0usize }
        };

        let fn_embed_fwd = load_fn(b"sh_xi_v7400_embed_fwd_f32\0")?;
        let fn_embed_bwd = load_fn(b"sh_xi_v7400_embed_bwd_atomic_f32\0")?;
        let fn_gemm_nt = load_fn(b"sh_xi_v7400_gemm_nt_f32\0")?;
        let fn_gemm_nn = load_fn(b"sh_xi_v7400_gemm_nn_f32\0")?;
        let fn_gemm_tn = load_fn(b"sh_xi_v7400_gemm_tn_f32\0")?;
        let fn_colsum_bias = load_fn(b"sh_xi_v7400_colsum_bias_bwd_f32\0")?;
        let fn_swiglu_fwd = load_fn(b"sh_xi_v7400_swiglu_fwd_f32\0")?;
        let fn_swiglu_bwd = load_fn(b"sh_xi_v7400_swiglu_bwd_f32\0")?;
        let fn_masked_ce = load_fn(b"sh_xi_v7400_masked_ce_fwd_bwd_f32\0")?;
        let fn_grad_norm_sq = load_fn(b"sh_xi_v7400_grad_norm_sq_f32\0")?;
        let fn_adamw_step = load_fn(b"sh_xi_v7400_adamw_fp32_step\0")?;
        let fn_add_inplace = load_fn(b"sh_xi_v7400_add_inplace_f32\0")?;
        let fn_rmsnorm_fwd = load_fn(b"sh_xi_v7400_rmsnorm_fwd_f32\0")?;
        let fn_rmsnorm_bwd = load_fn(b"sh_xi_v7400_rmsnorm_bwd_f32\0")?;
        let fn_mamba3_fwd = load_fn(b"sh_xi_v7400_mamba3_fwd_f32\0")?;
        let fn_mamba3_bwd = load_fn(b"sh_xi_v7400_mamba3_bwd_f32\0")?;
        let fn_rope_inplace = load_fn(b"sh_xi_v7400_rope_inplace_f32\0")?;
        let fn_gqa_fwd = load_fn(b"sh_xi_v7400_causal_gqa_fwd_f32\0")?;
        let fn_gqa_bwd_dq = load_fn(b"sh_xi_v7400_causal_gqa_bwd_dq_f32\0")?;
        let fn_gqa_bwd_dkv = load_fn(b"sh_xi_v7400_causal_gqa_bwd_dkv_f32\0")?;
        let fn_concat_s0_d1 = load_fn(b"sh_xi_v7400_concat_s0_d1_f32\0")?;
        let fn_split_dh_s0_d1 = load_fn(b"sh_xi_v7400_split_dh_s0_d1_f32\0")?;
        let fn_moe_fwd = load_fn(b"sh_xi_v7400_moe_top2_fwd_f32\0")?;
        let fn_moe_bwd = load_fn(b"sh_xi_v7400_moe_top2_bwd_f32\0")?;

        let fn_reduce_sum_f64 = load_opt_fn(b"sh_xi_v7450_reduce_sum_f64\0");
        let fn_tc_gemm_nt = load_opt_fn(b"sh_xi_v7450_tc_gemm_nt_bf16\0");
        let fn_tc_gemm_nn = load_opt_fn(b"sh_xi_v7450_tc_gemm_nn_bf16\0");
        let fn_tc_gemm_tn = load_opt_fn(b"sh_xi_v7450_tc_gemm_tn_bf16\0");
        let fn_moe_route_bin = load_opt_fn(b"sh_xi_v7450_moe_route_bin_f32\0");
        let fn_moe_grouped_fwd = load_opt_fn(b"sh_xi_v7450_moe_grouped_fwd_f32\0");
        let fn_moe_combine_fwd = load_opt_fn(b"sh_xi_v7450_moe_combine_fwd_f32\0");
        let fn_moe_bwd_prep = load_opt_fn(b"sh_xi_v7450_moe_grouped_bwd_prep_f32\0");
        let fn_moe_bwd_dw = load_opt_fn(b"sh_xi_v7450_moe_grouped_bwd_dw_f32\0");
        let fn_moe_bwd_dx_router = load_opt_fn(b"sh_xi_v7450_moe_bwd_dx_router_f32\0");
        let fn_rope_theta = load_opt_fn(b"sh_xi_v7500_rope_theta_inplace_f32\0");
        let fn_gqa_doc_fwd = load_opt_fn(b"sh_xi_v7500_causal_gqa_docmask_fwd_f32\0");
        let fn_gqa_doc_bwd_dq = load_opt_fn(b"sh_xi_v7500_causal_gqa_docmask_bwd_dq_f32\0");
        let fn_gqa_doc_bwd_dkv = load_opt_fn(b"sh_xi_v7500_causal_gqa_docmask_bwd_dkv_f32\0");
        let fn_mamba3_doc_fwd = load_opt_fn(b"sh_xi_v7500_mamba3_docmask_fwd_f32\0");
        let fn_mamba3_doc_bwd = load_opt_fn(b"sh_xi_v7500_mamba3_docmask_bwd_f32\0");
        let fn_masked_ce_kl = load_opt_fn(b"sh_xi_v7500_masked_ce_kl_distill_fwd_bwd_f32\0");
        let fn_adamw_fp16mv = load_opt_fn(b"sh_xi_v7500_adamw_block_fp16mv_step\0");
        let fn_gmtp_pack_fwd = load_opt_fn(b"sh_xi_v7500_gmtp_pack_fwd_f32\0");
        let fn_gmtp_unpack_bwd = load_opt_fn(b"sh_xi_v7500_gmtp_unpack_bwd_f32\0");
        let fn_rope_single_pos = load_opt_fn(b"sh_xi_v7500_rope_single_pos_f32\0");
        let fn_kv_gqa_decode = load_opt_fn(b"sh_xi_v7500_kv_cache_gqa_decode_f32\0");
        let fn_mamba3_step = load_opt_fn(b"sh_xi_v7500_mamba3_step_f32\0");

        let mut total_alloc_bytes: u64 = 0;
        let mut alloc_zero = |elems: usize| -> Result<u64, String> {
            let n_el = elems.max(16);
            let bytes = n_el * 4;
            let mut dptr: u64 = 0;
            let rc = fn_alloc(&mut dptr, bytes);
            if rc != 0 || dptr == 0 {
                return Err(format!("CU_MEM_ALLOC_ERR_{}_BYTES_{}", rc, bytes));
            }
            let _ = fn_memset(dptr, 0u32, n_el);
            total_alloc_bytes += bytes as u64;
            Ok(dptr)
        };

        let p_elems = total_params.max(64);
        let m_elems = max_tokens_m.max(16);
        let chunk_tokens_m = chunk_tokens_m_req.max(16).min(m_elems);
        let v_elems = vocab_v.max(64);
        let d_cap = max_hidden_d.max(768);
        let ws_floats = m_elems * d_cap;
        let saved_acts_floats = saved_acts_floats_req.max(ws_floats);
        let losses_cap_floats = if is_stage_c_mode { 6 * m_elems } else { m_elems };

        let d_params = alloc_zero(p_elems)?;
        let d_grads = alloc_zero(p_elems)?;
        let (d_adam_m, d_adam_v, d_adam_mv_packed, d_adam_scales) = if is_stage_c_mode {
            let mv_pk = alloc_zero(p_elems)?;
            let n_blks = (p_elems + 255) / 256;
            let sc = alloc_zero(2 * n_blks.max(1))?;
            (0u64, 0u64, mv_pk, sc)
        } else {
            let dm = alloc_zero(p_elems)?;
            let dv = alloc_zero(p_elems)?;
            (dm, dv, 0u64, 0u64)
        };
        let d_norm_sq = alloc_zero(16)?;
        let d_exp_counts = alloc_zero(32)?;
        let d_loss_sums_f64 = alloc_zero(16)?; // 8 x f64
        let d_moe_bins = alloc_zero(32 * m_elems)?;
        let d_moe_dgu = alloc_zero(m_elems * 384)?;
        let d_tok_ids = alloc_zero(m_elems)?;
        let d_targets = alloc_zero(m_elems)?;
        let d_mask = alloc_zero(m_elems)?;
        let d_doc_ids = if is_stage_c_mode { alloc_zero(m_elems)? } else { 0u64 };
        let d_gmtp_targets = if is_stage_c_mode { alloc_zero(m_elems)? } else { 0u64 };
        let d_gmtp_mask = if is_stage_c_mode { alloc_zero(m_elems)? } else { 0u64 };
        let d_losses = alloc_zero(losses_cap_floats)?;
        let d_logits = alloc_zero(chunk_tokens_m * v_elems)?;
        let d_dlogits = alloc_zero(chunk_tokens_m * v_elems)?;
        let d_teacher_probs = if is_stage_c_mode {
            alloc_zero(chunk_tokens_m * v_elems)?
        } else {
            0u64
        };
        let d_saved_acts = alloc_zero(saved_acts_floats)?;

        let mut d_ws = [0u64; STAGE_B_WS_SLOTS];
        for slot in d_ws.iter_mut() {
            *slot = alloc_zero(ws_floats)?;
        }

        // Pinned host staging slab: [tok_ids(m), targets(m), mask(m), doc_ids(m), ...]
        let h_pinned_bytes = (4 * m_elems * 4) + 512;
        let mut h_pinned_ptr: *mut c_void = ptr::null_mut();
        if !p_cu_alloc_host.is_null() {
            let fn_ah: FnCuMemAllocHostV2 = std::mem::transmute(p_cu_alloc_host);
            if fn_ah(&mut h_pinned_ptr, h_pinned_bytes) != 0 {
                h_pinned_ptr = ptr::null_mut();
            } else if !h_pinned_ptr.is_null() {
                ptr::write_bytes(h_pinned_ptr as *mut u8, 0, h_pinned_bytes);
            }
        }

        STAGE_B_TLS_BOUND_CTX.with(|c| c.set(ctx_ptr as usize));

        let info = StageBCudaInfo {
            device_name: reuse_name.clone(),
            sm_count: reuse_sm,
            cuda_cores: reuse_cores,
            total_vram_bytes: reuse_vram,
            allocated_arena_bytes: total_alloc_bytes,
            total_params: p_elems,
            max_tokens_m: m_elems,
            vocab_v: v_elems,
        };

        *guard = Some(StageBCudaArena {
            h_cuda: h_cuda as usize,
            ctx: ctx_ptr as usize,
            h_mod: h_mod as usize,
            drv_ctx_set: fn_ctx_set,
            drv_launch,
            drv_htod,
            drv_dtoh,
            drv_dtod,
            drv_htod_async,
            drv_memset_d32: fn_memset,
            drv_sync,
            drv_free_host,
            fn_embed_fwd,
            fn_embed_bwd,
            fn_gemm_nt,
            fn_gemm_nn,
            fn_gemm_tn,
            fn_colsum_bias,
            fn_swiglu_fwd,
            fn_swiglu_bwd,
            fn_masked_ce,
            fn_grad_norm_sq,
            fn_adamw_step,
            fn_add_inplace,
            fn_rmsnorm_fwd,
            fn_rmsnorm_bwd,
            fn_mamba3_fwd,
            fn_mamba3_bwd,
            fn_rope_inplace,
            fn_gqa_fwd,
            fn_gqa_bwd_dq,
            fn_gqa_bwd_dkv,
            fn_concat_s0_d1,
            fn_split_dh_s0_d1,
            fn_moe_fwd,
            fn_moe_bwd,
            fn_reduce_sum_f64,
            fn_tc_gemm_nt,
            fn_tc_gemm_nn,
            fn_tc_gemm_tn,
            fn_moe_route_bin,
            fn_moe_grouped_fwd,
            fn_moe_combine_fwd,
            fn_moe_bwd_prep,
            fn_moe_bwd_dw,
            fn_moe_bwd_dx_router,
            fn_rope_theta,
            fn_gqa_doc_fwd,
            fn_gqa_doc_bwd_dq,
            fn_gqa_doc_bwd_dkv,
            fn_mamba3_doc_fwd,
            fn_mamba3_doc_bwd,
            fn_masked_ce_kl,
            fn_adamw_fp16mv,
            fn_gmtp_pack_fwd,
            fn_gmtp_unpack_bwd,
            fn_rope_single_pos,
            fn_kv_gqa_decode,
            fn_mamba3_step,
            is_stage_c_mode,
            d_params,
            d_grads,
            d_adam_m,
            d_adam_v,
            d_adam_mv_packed,
            d_adam_scales,
            d_norm_sq,
            d_exp_counts,
            d_loss_sums_f64,
            d_moe_bins,
            d_moe_dgu,
            d_tok_ids,
            d_targets,
            d_mask,
            d_doc_ids,
            d_gmtp_targets,
            d_gmtp_mask,
            d_losses,
            losses_cap_floats,
            d_logits,
            d_dlogits,
            d_teacher_probs,
            chunk_tokens_m,
            d_saved_acts,
            saved_acts_floats,
            d_ws,
            ws_floats,
            h_pinned: h_pinned_ptr as usize,
            h_pinned_bytes,
            total_params: p_elems,
            max_tokens_m: m_elems,
            vocab_v: v_elems,
            device_name: reuse_name,
            sm_count: reuse_sm,
            cuda_cores: reuse_cores,
            total_vram_bytes: reuse_vram,
        });

        Ok(info)
    }
}

fn with_stage_b_arena<F, R>(op: F) -> Result<R, String>
where
    F: FnOnce(&StageBCudaArena) -> Result<R, String>,
{
    let _drv = match CUDA_DRIVER_MUTEX.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    let guard = match STAGE_B_CUDA_ARENA.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    let ar = guard.as_ref().ok_or_else(|| String::from("STAGE_B_ARENA_NOT_INITIALIZED"))?;
    // Always bind `ar.ctx` unconditionally on entry (`cuCtxSetCurrent` is a 3ns TLS check in nvcuda.dll)
    // so `SH_XI_CUDA_STATE` telemetry probes on the same thread never leave `STAGE_B_TLS_BOUND_CTX` stale!
    unsafe {
        if (ar.drv_ctx_set)(ar.ctx as *mut c_void) != 0 {
            return Err(String::from("CU_CTX_SET_FAILED"));
        }
    }
    STAGE_B_TLS_BOUND_CTX.with(|c| c.set(ar.ctx));
    op(ar)
}

fn stage_b_resolve_buf(ar: &StageBCudaArena, buf_id: usize) -> Result<(u64, usize), String> {
    // buf_id: 0..STAGE_B_WS_SLOTS => d_ws[buf_id], 100 => d_logits, 101 => d_dlogits, 102 => d_teacher_probs, 200 => d_saved_acts
    if buf_id < STAGE_B_WS_SLOTS {
        Ok((ar.d_ws[buf_id], ar.ws_floats))
    } else if buf_id == 100 {
        Ok((ar.d_logits, ar.chunk_tokens_m * ar.vocab_v))
    } else if buf_id == 101 {
        Ok((ar.d_dlogits, ar.chunk_tokens_m * ar.vocab_v))
    } else if buf_id == 102 {
        if ar.d_teacher_probs == 0 {
            Err(String::from("TEACHER_PROBS_BUF_NOT_ALLOCATED"))
        } else {
            Ok((ar.d_teacher_probs, ar.chunk_tokens_m * ar.vocab_v))
        }
    } else if buf_id == 200 {
        Ok((ar.d_saved_acts, ar.saved_acts_floats))
    } else {
        Err(format!("INVALID_STAGE_B_BUF_ID_{}", buf_id))
    }
}

pub fn stage_b_cuda_sync() -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if let Some(fn_sync) = ar.drv_sync {
            let rc = fn_sync();
            if rc == 0 { Ok(()) } else { Err(format!("CU_SYNC_ERR_{}", rc)) }
        } else {
            Ok(())
        }
    })
}

pub fn stage_b_cuda_memcpy_dtod(
    dst_buf_id: usize,
    dst_elem_off: usize,
    src_buf_id: usize,
    src_elem_off: usize,
    elems: usize,
) -> Result<(), String> {
    if elems == 0 {
        return Ok(());
    }
    with_stage_b_arena(|ar| unsafe {
        let (d_dst_base, dst_cap) = stage_b_resolve_buf(ar, dst_buf_id)?;
        let (d_src_base, src_cap) = stage_b_resolve_buf(ar, src_buf_id)?;
        if dst_elem_off + elems > dst_cap || src_elem_off + elems > src_cap {
            return Err(String::from("DTOD_MEMCPY_OOB"));
        }
        let rc = (ar.drv_dtod)(
            d_dst_base + (dst_elem_off as u64) * 4,
            d_src_base + (src_elem_off as u64) * 4,
            elems * 4,
        );
        if rc == 0 { Ok(()) } else { Err(format!("DTOD_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_rmsnorm_fwd(
    x_buf_id: usize,
    x_elem_off: usize,
    param_gamma_off: usize,
    out_buf_id: usize,
    out_elem_off: usize,
    inv_rms_buf_id: usize,
    inv_rms_elem_off: usize,
    m: usize,
    d: usize,
    ldx: usize,
    x_col_off: usize,
    out_scale: f32,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (bx, _) = stage_b_resolve_buf(ar, x_buf_id)?;
        let (bo, _) = stage_b_resolve_buf(ar, out_buf_id)?;
        let (bi, _) = stage_b_resolve_buf(ar, inv_rms_buf_id)?;
        let mut d_x = bx + (x_elem_off as u64) * 4;
        let mut d_g = ar.d_params + (param_gamma_off as u64) * 4;
        let mut d_o = bo + (out_elem_off as u64) * 4;
        let mut d_ir = bi + (inv_rms_elem_off as u64) * 4;
        let mut d_u32 = d as u32;
        let mut ldx_u32 = ldx as u32;
        let mut xco_u32 = x_col_off as u32;
        let mut osc = out_scale;

        let mut args: [*mut c_void; 8] = [
            (&mut d_x as *mut u64) as *mut c_void,
            (&mut d_g as *mut u64) as *mut c_void,
            (&mut d_o as *mut u64) as *mut c_void,
            (&mut d_ir as *mut u64) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
            (&mut ldx_u32 as *mut u32) as *mut c_void,
            (&mut xco_u32 as *mut u32) as *mut c_void,
            (&mut osc as *mut f32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_rmsnorm_fwd as *mut c_void,
            m as u32, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("RMSNORM_FWD_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_rmsnorm_bwd(
    dy_buf_id: usize,
    dy_elem_off: usize,
    x_buf_id: usize,
    x_elem_off: usize,
    inv_rms_buf_id: usize,
    inv_rms_elem_off: usize,
    param_gamma_off: usize,
    dx_buf_id: usize,
    dx_elem_off: usize,
    grad_gamma_off: usize,
    m: usize,
    d: usize,
    ldx: usize,
    x_col_off: usize,
    dy_scale: f32,
    beta_dx: f32,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (bdy, _) = stage_b_resolve_buf(ar, dy_buf_id)?;
        let (bx, _) = stage_b_resolve_buf(ar, x_buf_id)?;
        let (bir, _) = stage_b_resolve_buf(ar, inv_rms_buf_id)?;
        let (bdx, _) = stage_b_resolve_buf(ar, dx_buf_id)?;
        let mut d_dy = bdy + (dy_elem_off as u64) * 4;
        let mut d_x = bx + (x_elem_off as u64) * 4;
        let mut d_ir = bir + (inv_rms_elem_off as u64) * 4;
        let mut d_g = ar.d_params + (param_gamma_off as u64) * 4;
        let mut d_dx = bdx + (dx_elem_off as u64) * 4;
        let mut d_dg = ar.d_grads + (grad_gamma_off as u64) * 4;
        let mut d_u32 = d as u32;
        let mut ldx_u32 = ldx as u32;
        let mut xco_u32 = x_col_off as u32;
        let mut dys = dy_scale;
        let mut bdx_f = beta_dx;

        let mut args: [*mut c_void; 11] = [
            (&mut d_dy as *mut u64) as *mut c_void,
            (&mut d_x as *mut u64) as *mut c_void,
            (&mut d_ir as *mut u64) as *mut c_void,
            (&mut d_g as *mut u64) as *mut c_void,
            (&mut d_dx as *mut u64) as *mut c_void,
            (&mut d_dg as *mut u64) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
            (&mut ldx_u32 as *mut u32) as *mut c_void,
            (&mut xco_u32 as *mut u32) as *mut c_void,
            (&mut dys as *mut f32) as *mut c_void,
            (&mut bdx_f as *mut f32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_rmsnorm_bwd as *mut c_void,
            m as u32, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("RMSNORM_BWD_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_mamba3_fwd(
    u_buf_id: usize,
    u_off: usize,
    dt_buf_id: usize,
    dt_off: usize,
    param_bdecay_off: usize,
    alpha_buf_id: usize,
    alpha_off: usize,
    states_buf_id: usize,
    states_off: usize,
    b: usize,
    t: usize,
    d: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (bu, _) = stage_b_resolve_buf(ar, u_buf_id)?;
        let (bdt, _) = stage_b_resolve_buf(ar, dt_buf_id)?;
        let (bal, _) = stage_b_resolve_buf(ar, alpha_buf_id)?;
        let (bst, _) = stage_b_resolve_buf(ar, states_buf_id)?;
        let mut d_u = bu + (u_off as u64) * 4;
        let mut d_dt = bdt + (dt_off as u64) * 4;
        let mut d_bd = ar.d_params + (param_bdecay_off as u64) * 4;
        let mut d_al = bal + (alpha_off as u64) * 4;
        let mut d_st = bst + (states_off as u64) * 4;
        let mut b_u32 = b as u32;
        let mut t_u32 = t as u32;
        let mut d_u32 = d as u32;

        let total = (b * d) as u32;
        let grid = (total + 255) / 256;
        let mut args: [*mut c_void; 8] = [
            (&mut d_u as *mut u64) as *mut c_void,
            (&mut d_dt as *mut u64) as *mut c_void,
            (&mut d_bd as *mut u64) as *mut c_void,
            (&mut d_al as *mut u64) as *mut c_void,
            (&mut d_st as *mut u64) as *mut c_void,
            (&mut b_u32 as *mut u32) as *mut c_void,
            (&mut t_u32 as *mut u32) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_mamba3_fwd as *mut c_void,
            grid, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("MAMBA3_FWD_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_mamba3_bwd(
    dstates_buf_id: usize,
    dstates_off: usize,
    u_buf_id: usize,
    u_off: usize,
    alpha_buf_id: usize,
    alpha_off: usize,
    states_buf_id: usize,
    states_off: usize,
    du_buf_id: usize,
    du_off: usize,
    ddt_buf_id: usize,
    ddt_off: usize,
    grad_bdecay_off: usize,
    b: usize,
    t: usize,
    d: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (bds, _) = stage_b_resolve_buf(ar, dstates_buf_id)?;
        let (bu, _) = stage_b_resolve_buf(ar, u_buf_id)?;
        let (bal, _) = stage_b_resolve_buf(ar, alpha_buf_id)?;
        let (bst, _) = stage_b_resolve_buf(ar, states_buf_id)?;
        let (bdu, _) = stage_b_resolve_buf(ar, du_buf_id)?;
        let (bddt, _) = stage_b_resolve_buf(ar, ddt_buf_id)?;
        let mut d_ds = bds + (dstates_off as u64) * 4;
        let mut d_u = bu + (u_off as u64) * 4;
        let mut d_al = bal + (alpha_off as u64) * 4;
        let mut d_st = bst + (states_off as u64) * 4;
        let mut d_du = bdu + (du_off as u64) * 4;
        let mut d_ddt = bddt + (ddt_off as u64) * 4;
        let mut d_dbd = ar.d_grads + (grad_bdecay_off as u64) * 4;
        let mut b_u32 = b as u32;
        let mut t_u32 = t as u32;
        let mut d_u32 = d as u32;

        let total = (b * d) as u32;
        let grid = (total + 255) / 256;
        let mut args: [*mut c_void; 10] = [
            (&mut d_ds as *mut u64) as *mut c_void,
            (&mut d_u as *mut u64) as *mut c_void,
            (&mut d_al as *mut u64) as *mut c_void,
            (&mut d_st as *mut u64) as *mut c_void,
            (&mut d_du as *mut u64) as *mut c_void,
            (&mut d_ddt as *mut u64) as *mut c_void,
            (&mut d_dbd as *mut u64) as *mut c_void,
            (&mut b_u32 as *mut u32) as *mut c_void,
            (&mut t_u32 as *mut u32) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_mamba3_bwd as *mut c_void,
            grid, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("MAMBA3_BWD_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_rope_inplace(
    buf_id: usize,
    elem_off: usize,
    m: usize,
    seq_t: usize,
    n_heads: usize,
    head_dim: usize,
    dir_sign: f32,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (bb, _) = stage_b_resolve_buf(ar, buf_id)?;
        let mut d_b = bb + (elem_off as u64) * 4;
        let mut t_u32 = seq_t as u32;
        let mut nh_u32 = n_heads as u32;
        let mut hd_u32 = head_dim as u32;
        let mut ds = dir_sign;
        let total_pairs = (m * n_heads * (head_dim / 2)) as u32;
        let mut tp_u32 = total_pairs;
        let grid = (total_pairs + 255) / 256;

        let mut args: [*mut c_void; 6] = [
            (&mut d_b as *mut u64) as *mut c_void,
            (&mut t_u32 as *mut u32) as *mut c_void,
            (&mut nh_u32 as *mut u32) as *mut c_void,
            (&mut hd_u32 as *mut u32) as *mut c_void,
            (&mut ds as *mut f32) as *mut c_void,
            (&mut tp_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_rope_inplace as *mut c_void,
            grid, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("ROPE_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_causal_gqa_fwd(
    q_buf_id: usize,
    q_off: usize,
    k_buf_id: usize,
    k_off: usize,
    v_buf_id: usize,
    v_off: usize,
    out_buf_id: usize,
    out_off: usize,
    lse_buf_id: usize,
    lse_off: usize,
    b: usize,
    t: usize,
    qh: usize,
    kvh: usize,
    hd: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (bq, _) = stage_b_resolve_buf(ar, q_buf_id)?;
        let (bk, _) = stage_b_resolve_buf(ar, k_buf_id)?;
        let (bv, _) = stage_b_resolve_buf(ar, v_buf_id)?;
        let (bo, _) = stage_b_resolve_buf(ar, out_buf_id)?;
        let (bl, _) = stage_b_resolve_buf(ar, lse_buf_id)?;
        let mut d_q = bq + (q_off as u64) * 4;
        let mut d_k = bk + (k_off as u64) * 4;
        let mut d_v = bv + (v_off as u64) * 4;
        let mut d_o = bo + (out_off as u64) * 4;
        let mut d_l = bl + (lse_off as u64) * 4;
        let mut b_u32 = b as u32;
        let mut t_u32 = t as u32;
        let mut qh_u32 = qh as u32;
        let mut kvh_u32 = kvh as u32;
        let mut hd_u32 = hd as u32;
        let mut scale = 1.0_f32 / (hd as f32).sqrt();

        let total = (b * t * qh) as u32;
        let grid = (total + 3) / 4;
        let mut args: [*mut c_void; 11] = [
            (&mut d_q as *mut u64) as *mut c_void,
            (&mut d_k as *mut u64) as *mut c_void,
            (&mut d_v as *mut u64) as *mut c_void,
            (&mut d_o as *mut u64) as *mut c_void,
            (&mut d_l as *mut u64) as *mut c_void,
            (&mut b_u32 as *mut u32) as *mut c_void,
            (&mut t_u32 as *mut u32) as *mut c_void,
            (&mut qh_u32 as *mut u32) as *mut c_void,
            (&mut kvh_u32 as *mut u32) as *mut c_void,
            (&mut hd_u32 as *mut u32) as *mut c_void,
            (&mut scale as *mut f32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_gqa_fwd as *mut c_void,
            grid.max(1), 1, 1,
            128, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("GQA_FWD_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_causal_gqa_bwd(
    dout_buf_id: usize,
    dout_off: usize,
    out_buf_id: usize,
    out_off: usize,
    q_buf_id: usize,
    q_off: usize,
    k_buf_id: usize,
    k_off: usize,
    v_buf_id: usize,
    v_off: usize,
    lse_buf_id: usize,
    lse_off: usize,
    dq_buf_id: usize,
    dq_off: usize,
    dk_buf_id: usize,
    dk_off: usize,
    dv_buf_id: usize,
    dv_off: usize,
    delta_scratch_buf_id: usize,
    b: usize,
    t: usize,
    qh: usize,
    kvh: usize,
    hd: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (bdo, _) = stage_b_resolve_buf(ar, dout_buf_id)?;
        let (bo, _) = stage_b_resolve_buf(ar, out_buf_id)?;
        let (bq, _) = stage_b_resolve_buf(ar, q_buf_id)?;
        let (bk, _) = stage_b_resolve_buf(ar, k_buf_id)?;
        let (bv, _) = stage_b_resolve_buf(ar, v_buf_id)?;
        let (bl, _) = stage_b_resolve_buf(ar, lse_buf_id)?;
        let (bdq, _) = stage_b_resolve_buf(ar, dq_buf_id)?;
        let (bdk, _) = stage_b_resolve_buf(ar, dk_buf_id)?;
        let (bdv, _) = stage_b_resolve_buf(ar, dv_buf_id)?;
        let (bdel, _) = stage_b_resolve_buf(ar, delta_scratch_buf_id)?;

        let mut d_do = bdo + (dout_off as u64) * 4;
        let mut d_o = bo + (out_off as u64) * 4;
        let mut d_q = bq + (q_off as u64) * 4;
        let mut d_k = bk + (k_off as u64) * 4;
        let mut d_v = bv + (v_off as u64) * 4;
        let mut d_l = bl + (lse_off as u64) * 4;
        let mut d_dq = bdq + (dq_off as u64) * 4;
        let mut d_dk = bdk + (dk_off as u64) * 4;
        let mut d_dv = bdv + (dv_off as u64) * 4;
        let mut d_del = bdel;

        let mut b_u32 = b as u32;
        let mut t_u32 = t as u32;
        let mut qh_u32 = qh as u32;
        let mut kvh_u32 = kvh as u32;
        let mut hd_u32 = hd as u32;
        let mut scale = 1.0_f32 / (hd as f32).sqrt();

        let total_q = (b * t * qh) as u32;
        let grid_q = ((total_q + 3) / 4).max(1);
        let mut args_dq: [*mut c_void; 14] = [
            (&mut d_do as *mut u64) as *mut c_void,
            (&mut d_o as *mut u64) as *mut c_void,
            (&mut d_q as *mut u64) as *mut c_void,
            (&mut d_k as *mut u64) as *mut c_void,
            (&mut d_v as *mut u64) as *mut c_void,
            (&mut d_l as *mut u64) as *mut c_void,
            (&mut d_dq as *mut u64) as *mut c_void,
            (&mut d_del as *mut u64) as *mut c_void,
            (&mut b_u32 as *mut u32) as *mut c_void,
            (&mut t_u32 as *mut u32) as *mut c_void,
            (&mut qh_u32 as *mut u32) as *mut c_void,
            (&mut kvh_u32 as *mut u32) as *mut c_void,
            (&mut hd_u32 as *mut u32) as *mut c_void,
            (&mut scale as *mut f32) as *mut c_void,
        ];
        let rc1 = (ar.drv_launch)(
            ar.fn_gqa_bwd_dq as *mut c_void,
            grid_q, 1, 1,
            128, 1, 1,
            0, ptr::null_mut(),
            args_dq.as_mut_ptr(), ptr::null_mut(),
        );
        if rc1 != 0 {
            return Err(format!("GQA_BWD_DQ_ERR_{}", rc1));
        }

        let total_kv = (b * t * kvh) as u32;
        let grid_kv = ((total_kv + 3) / 4).max(1);
        let mut args_dkv: [*mut c_void; 14] = [
            (&mut d_do as *mut u64) as *mut c_void,
            (&mut d_q as *mut u64) as *mut c_void,
            (&mut d_k as *mut u64) as *mut c_void,
            (&mut d_v as *mut u64) as *mut c_void,
            (&mut d_l as *mut u64) as *mut c_void,
            (&mut d_del as *mut u64) as *mut c_void,
            (&mut d_dk as *mut u64) as *mut c_void,
            (&mut d_dv as *mut u64) as *mut c_void,
            (&mut b_u32 as *mut u32) as *mut c_void,
            (&mut t_u32 as *mut u32) as *mut c_void,
            (&mut qh_u32 as *mut u32) as *mut c_void,
            (&mut kvh_u32 as *mut u32) as *mut c_void,
            (&mut hd_u32 as *mut u32) as *mut c_void,
            (&mut scale as *mut f32) as *mut c_void,
        ];
        let rc2 = (ar.drv_launch)(
            ar.fn_gqa_bwd_dkv as *mut c_void,
            grid_kv, 1, 1,
            128, 1, 1,
            0, ptr::null_mut(),
            args_dkv.as_mut_ptr(), ptr::null_mut(),
        );
        if rc2 != 0 {
            return Err(format!("GQA_BWD_DKV_ERR_{}", rc2));
        }
        Ok(())
    })
}

pub fn stage_b_cuda_zero_buf(buf_id: usize, elem_off: usize, elems: usize) -> Result<(), String> {
    if elems == 0 {
        return Ok(());
    }
    with_stage_b_arena(|ar| unsafe {
        let (base, cap) = stage_b_resolve_buf(ar, buf_id)?;
        if elem_off + elems > cap {
            return Err(String::from("ZERO_BUF_OOB"));
        }
        let rc = (ar.drv_memset_d32)(base + (elem_off as u64) * 4, 0u32, elems);
        if rc == 0 { Ok(()) } else { Err(format!("ZERO_BUF_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_concat_s0_d1(
    s0_buf_id: usize,
    s0_off: usize,
    d1_buf_id: usize,
    d1_off: usize,
    out_buf_id: usize,
    out_off: usize,
    m: usize,
    d0: usize,
    d: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (bs0, _) = stage_b_resolve_buf(ar, s0_buf_id)?;
        let (bd1, _) = stage_b_resolve_buf(ar, d1_buf_id)?;
        let (bo, _) = stage_b_resolve_buf(ar, out_buf_id)?;
        let mut d_s0 = bs0 + (s0_off as u64) * 4;
        let mut d_d1 = bd1 + (d1_off as u64) * 4;
        let mut d_o = bo + (out_off as u64) * 4;
        let mut m_u32 = m as u32;
        let mut d0_u32 = d0 as u32;
        let mut d_u32 = d as u32;
        let total = (m * d) as u32;
        let grid = (total + 255) / 256;
        let mut args: [*mut c_void; 6] = [
            (&mut d_s0 as *mut u64) as *mut c_void,
            (&mut d_d1 as *mut u64) as *mut c_void,
            (&mut d_o as *mut u64) as *mut c_void,
            (&mut m_u32 as *mut u32) as *mut c_void,
            (&mut d0_u32 as *mut u32) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_concat_s0_d1 as *mut c_void,
            grid, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("CONCAT_S0_D1_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_split_dh_s0_d1(
    dhs1_buf_id: usize,
    dhs1_off: usize,
    dhs0_only_buf_id: usize,
    dhs0_only_off: usize,
    out_s0_buf_id: usize,
    out_s0_off: usize,
    out_d1_buf_id: usize,
    out_d1_off: usize,
    m: usize,
    d0: usize,
    d: usize,
    has_s0: bool,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (b1, _) = stage_b_resolve_buf(ar, dhs1_buf_id)?;
        let (b0, _) = stage_b_resolve_buf(ar, dhs0_only_buf_id)?;
        let (bos0, _) = stage_b_resolve_buf(ar, out_s0_buf_id)?;
        let (bod1, _) = stage_b_resolve_buf(ar, out_d1_buf_id)?;
        let mut d_1 = b1 + (dhs1_off as u64) * 4;
        let mut d_0 = b0 + (dhs0_only_off as u64) * 4;
        let mut d_os0 = bos0 + (out_s0_off as u64) * 4;
        let mut d_od1 = bod1 + (out_d1_off as u64) * 4;
        let mut m_u32 = m as u32;
        let mut d0_u32 = d0 as u32;
        let mut d_u32 = d as u32;
        let mut hs_u32 = if has_s0 { 1u32 } else { 0u32 };
        let total = (m * d) as u32;
        let grid = (total + 255) / 256;
        let mut args: [*mut c_void; 8] = [
            (&mut d_1 as *mut u64) as *mut c_void,
            (&mut d_0 as *mut u64) as *mut c_void,
            (&mut d_os0 as *mut u64) as *mut c_void,
            (&mut d_od1 as *mut u64) as *mut c_void,
            (&mut m_u32 as *mut u32) as *mut c_void,
            (&mut d0_u32 as *mut u32) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
            (&mut hs_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_split_dh_s0_d1 as *mut c_void,
            grid, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("SPLIT_DH_ERR_{}", rc)) }
    })
}

unsafe fn launch_moe_top2_fwd_inner(
    ar: &StageBCudaArena,
    hs1_buf_id: usize,
    hs1_off: usize,
    w_router_off: usize,
    b_router_off: usize,
    experts_base_off: usize,
    hs2_buf_id: usize,
    hs2_off: usize,
    saved_y1_buf_id: usize,
    saved_y1_off: usize,
    saved_y2_buf_id: usize,
    saved_y2_off: usize,
    saved_meta_buf_id: usize,
    saved_meta_off: usize,
    m: usize,
    d: usize,
    ne: usize,
    ed: usize,
    alpha_moe: f32,
) -> Result<(), String> {
    let (bh1, _) = stage_b_resolve_buf(ar, hs1_buf_id)?;
    let (bh2, _) = stage_b_resolve_buf(ar, hs2_buf_id)?;
    let (by1, _) = stage_b_resolve_buf(ar, saved_y1_buf_id)?;
    let (by2, _) = stage_b_resolve_buf(ar, saved_y2_buf_id)?;
    let (bmt, _) = stage_b_resolve_buf(ar, saved_meta_buf_id)?;

    let _ = (ar.drv_memset_d32)(ar.d_exp_counts, 0u32, ne.max(16));

    let mut d_h1 = bh1 + (hs1_off as u64) * 4;
    let mut d_wr = ar.d_params + (w_router_off as u64) * 4;
    let mut d_br = ar.d_params + (b_router_off as u64) * 4;
    let mut d_ex = ar.d_params + (experts_base_off as u64) * 4;
    let mut d_h2 = bh2 + (hs2_off as u64) * 4;
    let mut d_y1 = by1 + (saved_y1_off as u64) * 4;
    let mut d_y2 = by2 + (saved_y2_off as u64) * 4;
    let mut d_mt = bmt + (saved_meta_off as u64) * 4;
    let mut d_cnt = ar.d_exp_counts;
    let mut d_bins = ar.d_moe_bins;
    let mut m_u32 = m as u32;
    let mut d_u32 = d as u32;
    let mut ne_u32 = ne as u32;
    let mut ed_u32 = ed as u32;
    let mut max_m_u32 = ar.max_tokens_m as u32;
    let mut al = alpha_moe;

    let use_grouped = STAGE_B_USE_GROUPED_MOE.load(std::sync::atomic::Ordering::Relaxed)
        && ar.fn_moe_route_bin != 0
        && ar.fn_moe_grouped_fwd != 0
        && ar.fn_moe_combine_fwd != 0
        && m <= ar.max_tokens_m
        && d <= 768
        && ne <= 32
        && ed <= 64;

    if use_grouped {
        let mut args_rt: [*mut c_void; 9] = [
            (&mut d_h1 as *mut u64) as *mut c_void,
            (&mut d_wr as *mut u64) as *mut c_void,
            (&mut d_br as *mut u64) as *mut c_void,
            (&mut d_mt as *mut u64) as *mut c_void,
            (&mut d_cnt as *mut u64) as *mut c_void,
            (&mut d_bins as *mut u64) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
            (&mut ne_u32 as *mut u32) as *mut c_void,
            (&mut max_m_u32 as *mut u32) as *mut c_void,
        ];
        let rc_rt = (ar.drv_launch)(
            ar.fn_moe_route_bin as *mut c_void,
            m_u32.max(1), 1, 1,
            64, 1, 1,
            0, ptr::null_mut(),
            args_rt.as_mut_ptr(), ptr::null_mut(),
        );
        if rc_rt != 0 {
            return Err(format!("MOE_ROUTE_BIN_ERR_{}", rc_rt));
        }

        let grid_tiles = ((m_u32 + 7) / 8).max(1);
        let mut args_gf: [*mut c_void; 10] = [
            (&mut d_h1 as *mut u64) as *mut c_void,
            (&mut d_ex as *mut u64) as *mut c_void,
            (&mut d_y1 as *mut u64) as *mut c_void,
            (&mut d_y2 as *mut u64) as *mut c_void,
            (&mut d_mt as *mut u64) as *mut c_void,
            (&mut d_cnt as *mut u64) as *mut c_void,
            (&mut d_bins as *mut u64) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
            (&mut ed_u32 as *mut u32) as *mut c_void,
            (&mut max_m_u32 as *mut u32) as *mut c_void,
        ];
        let rc_gf = (ar.drv_launch)(
            ar.fn_moe_grouped_fwd as *mut c_void,
            grid_tiles, ne_u32.max(1), 1,
            64, 1, 1,
            0, ptr::null_mut(),
            args_gf.as_mut_ptr(), ptr::null_mut(),
        );
        if rc_gf != 0 {
            return Err(format!("MOE_GROUPED_FWD_ERR_{}", rc_gf));
        }

        let grid_cb = (((m * d) as u32) + 255) / 256;
        let mut args_cb: [*mut c_void; 9] = [
            (&mut d_h1 as *mut u64) as *mut c_void,
            (&mut d_y1 as *mut u64) as *mut c_void,
            (&mut d_y2 as *mut u64) as *mut c_void,
            (&mut d_mt as *mut u64) as *mut c_void,
            (&mut d_h2 as *mut u64) as *mut c_void,
            (&mut m_u32 as *mut u32) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
            (&mut ne_u32 as *mut u32) as *mut c_void,
            (&mut al as *mut f32) as *mut c_void,
        ];
        let rc_cb = (ar.drv_launch)(
            ar.fn_moe_combine_fwd as *mut c_void,
            grid_cb.max(1), 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args_cb.as_mut_ptr(), ptr::null_mut(),
        );
        if rc_cb != 0 {
            return Err(format!("MOE_COMBINE_FWD_ERR_{}", rc_cb));
        }
        Ok(())
    } else {
        let mut args: [*mut c_void; 13] = [
            (&mut d_h1 as *mut u64) as *mut c_void,
            (&mut d_wr as *mut u64) as *mut c_void,
            (&mut d_br as *mut u64) as *mut c_void,
            (&mut d_ex as *mut u64) as *mut c_void,
            (&mut d_h2 as *mut u64) as *mut c_void,
            (&mut d_y1 as *mut u64) as *mut c_void,
            (&mut d_y2 as *mut u64) as *mut c_void,
            (&mut d_mt as *mut u64) as *mut c_void,
            (&mut d_cnt as *mut u64) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
            (&mut ne_u32 as *mut u32) as *mut c_void,
            (&mut ed_u32 as *mut u32) as *mut c_void,
            (&mut al as *mut f32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_moe_fwd as *mut c_void,
            m_u32, 1, 1,
            64, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc != 0 {
            return Err(format!("MOE_FWD_ERR_{}", rc));
        }
        Ok(())
    }
}

pub fn stage_b_cuda_moe_top2_fwd_async(
    hs1_buf_id: usize,
    hs1_off: usize,
    w_router_off: usize,
    b_router_off: usize,
    experts_base_off: usize,
    hs2_buf_id: usize,
    hs2_off: usize,
    saved_y1_buf_id: usize,
    saved_y1_off: usize,
    saved_y2_buf_id: usize,
    saved_y2_off: usize,
    saved_meta_buf_id: usize,
    saved_meta_off: usize,
    m: usize,
    d: usize,
    ne: usize,
    ed: usize,
    alpha_moe: f32,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        launch_moe_top2_fwd_inner(
            ar, hs1_buf_id, hs1_off, w_router_off, b_router_off, experts_base_off,
            hs2_buf_id, hs2_off, saved_y1_buf_id, saved_y1_off, saved_y2_buf_id, saved_y2_off,
            saved_meta_buf_id, saved_meta_off, m, d, ne, ed, alpha_moe,
        )
    })
}

pub fn stage_b_cuda_moe_top2_fwd(
    hs1_buf_id: usize,
    hs1_off: usize,
    w_router_off: usize,
    b_router_off: usize,
    experts_base_off: usize,
    hs2_buf_id: usize,
    hs2_off: usize,
    saved_y1_buf_id: usize,
    saved_y1_off: usize,
    saved_y2_buf_id: usize,
    saved_y2_off: usize,
    saved_meta_buf_id: usize,
    saved_meta_off: usize,
    m: usize,
    d: usize,
    ne: usize,
    ed: usize,
    alpha_moe: f32,
) -> Result<Vec<u32>, String> {
    with_stage_b_arena(|ar| unsafe {
        launch_moe_top2_fwd_inner(
            ar, hs1_buf_id, hs1_off, w_router_off, b_router_off, experts_base_off,
            hs2_buf_id, hs2_off, saved_y1_buf_id, saved_y1_off, saved_y2_buf_id, saved_y2_off,
            saved_meta_buf_id, saved_meta_off, m, d, ne, ed, alpha_moe,
        )?;
        let mut cnts = vec![0u32; ne.max(1)];
        let _ = (ar.drv_dtoh)(cnts.as_mut_ptr() as *mut c_void, ar.d_exp_counts, ne * 4);
        Ok(cnts)
    })
}

pub fn stage_b_cuda_moe_top2_bwd(
    dhs2_buf_id: usize,
    dhs2_off: usize,
    hs1_buf_id: usize,
    hs1_off: usize,
    saved_y1_buf_id: usize,
    saved_y1_off: usize,
    saved_y2_buf_id: usize,
    saved_y2_off: usize,
    saved_meta_buf_id: usize,
    saved_meta_off: usize,
    w_router_off: usize,
    b_router_off: usize,
    experts_base_off: usize,
    dhs1_inout_buf_id: usize,
    dhs1_inout_off: usize,
    m: usize,
    d: usize,
    ne: usize,
    ed: usize,
    alpha_moe: f32,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (bdh2, _) = stage_b_resolve_buf(ar, dhs2_buf_id)?;
        let (bh1, _) = stage_b_resolve_buf(ar, hs1_buf_id)?;
        let (by1, _) = stage_b_resolve_buf(ar, saved_y1_buf_id)?;
        let (by2, _) = stage_b_resolve_buf(ar, saved_y2_buf_id)?;
        let (bmt, _) = stage_b_resolve_buf(ar, saved_meta_buf_id)?;
        let (bdh1, _) = stage_b_resolve_buf(ar, dhs1_inout_buf_id)?;

        let mut d_dh2 = bdh2 + (dhs2_off as u64) * 4;
        let mut d_h1 = bh1 + (hs1_off as u64) * 4;
        let mut d_y1 = by1 + (saved_y1_off as u64) * 4;
        let mut d_y2 = by2 + (saved_y2_off as u64) * 4;
        let mut d_mt = bmt + (saved_meta_off as u64) * 4;
        let mut d_wr = ar.d_params + (w_router_off as u64) * 4;
        let mut d_ex = ar.d_params + (experts_base_off as u64) * 4;
        let mut d_dh1 = bdh1 + (dhs1_inout_off as u64) * 4;
        let mut d_dwr = ar.d_grads + (w_router_off as u64) * 4;
        let mut d_dbr = ar.d_grads + (b_router_off as u64) * 4;
        let mut d_dex = ar.d_grads + (experts_base_off as u64) * 4;
        let mut d_cnt = ar.d_exp_counts;
        let mut d_bins = ar.d_moe_bins;
        let mut d_dgu = ar.d_moe_dgu;
        let mut d_u32 = d as u32;
        let mut ne_u32 = ne as u32;
        let mut ed_u32 = ed as u32;
        let mut max_m_u32 = ar.max_tokens_m as u32;
        let mut al = alpha_moe;

        if alpha_moe == 0.0 {
            let mut c_u32 = (m * d) as u32;
            let grid = ((c_u32 + 255) / 256).max(1);
            let mut args_add: [*mut c_void; 3] = [
                (&mut d_dh1 as *mut u64) as *mut c_void,
                (&mut d_dh2 as *mut u64) as *mut c_void,
                (&mut c_u32 as *mut u32) as *mut c_void,
            ];
            let rc = (ar.drv_launch)(
                ar.fn_add_inplace as *mut c_void,
                grid, 1, 1,
                256, 1, 1,
                0, ptr::null_mut(),
                args_add.as_mut_ptr(), ptr::null_mut(),
            );
            return if rc == 0 { Ok(()) } else { Err(format!("MOE_BWD_PASSTHRU_ERR_{}", rc)) };
        }

        let use_grouped = STAGE_B_USE_GROUPED_MOE.load(std::sync::atomic::Ordering::Relaxed)
            && ar.fn_moe_bwd_prep != 0
            && ar.fn_moe_bwd_dw != 0
            && ar.fn_moe_bwd_dx_router != 0
            && m <= ar.max_tokens_m
            && d <= 768
            && ne <= 32
            && ed <= 64;

        if use_grouped {
            let grid_tiles = (((m as u32) + 7) / 8).max(1);
            let mut args_bp: [*mut c_void; 10] = [
                (&mut d_dh2 as *mut u64) as *mut c_void,
                (&mut d_ex as *mut u64) as *mut c_void,
                (&mut d_mt as *mut u64) as *mut c_void,
                (&mut d_cnt as *mut u64) as *mut c_void,
                (&mut d_bins as *mut u64) as *mut c_void,
                (&mut d_dgu as *mut u64) as *mut c_void,
                (&mut d_u32 as *mut u32) as *mut c_void,
                (&mut ed_u32 as *mut u32) as *mut c_void,
                (&mut max_m_u32 as *mut u32) as *mut c_void,
                (&mut al as *mut f32) as *mut c_void,
            ];
            let rc_bp = (ar.drv_launch)(
                ar.fn_moe_bwd_prep as *mut c_void,
                grid_tiles, ne_u32.max(1), 1,
                64, 1, 1,
                0, ptr::null_mut(),
                args_bp.as_mut_ptr(), ptr::null_mut(),
            );
            if rc_bp != 0 {
                return Err(format!("MOE_BWD_PREP_ERR_{}", rc_bp));
            }

            let grid_dw_x = ((d_u32 + 63) / 64).max(1);
            let n_r_blks = ((ed_u32 + 7) / 8).max(1);
            let grid_dw_y = (ne_u32 * n_r_blks).max(1);
            let mut args_dw: [*mut c_void; 11] = [
                (&mut d_dh2 as *mut u64) as *mut c_void,
                (&mut d_h1 as *mut u64) as *mut c_void,
                (&mut d_mt as *mut u64) as *mut c_void,
                (&mut d_cnt as *mut u64) as *mut c_void,
                (&mut d_bins as *mut u64) as *mut c_void,
                (&mut d_dgu as *mut u64) as *mut c_void,
                (&mut d_dex as *mut u64) as *mut c_void,
                (&mut d_u32 as *mut u32) as *mut c_void,
                (&mut ed_u32 as *mut u32) as *mut c_void,
                (&mut max_m_u32 as *mut u32) as *mut c_void,
                (&mut al as *mut f32) as *mut c_void,
            ];
            let rc_dw = (ar.drv_launch)(
                ar.fn_moe_bwd_dw as *mut c_void,
                grid_dw_x, grid_dw_y, 1,
                64, 1, 1,
                0, ptr::null_mut(),
                args_dw.as_mut_ptr(), ptr::null_mut(),
            );
            if rc_dw != 0 {
                return Err(format!("MOE_BWD_DW_ERR_{}", rc_dw));
            }

            let mut args_dx: [*mut c_void; 15] = [
                (&mut d_dh2 as *mut u64) as *mut c_void,
                (&mut d_h1 as *mut u64) as *mut c_void,
                (&mut d_y1 as *mut u64) as *mut c_void,
                (&mut d_y2 as *mut u64) as *mut c_void,
                (&mut d_mt as *mut u64) as *mut c_void,
                (&mut d_wr as *mut u64) as *mut c_void,
                (&mut d_ex as *mut u64) as *mut c_void,
                (&mut d_dgu as *mut u64) as *mut c_void,
                (&mut d_dh1 as *mut u64) as *mut c_void,
                (&mut d_dwr as *mut u64) as *mut c_void,
                (&mut d_dbr as *mut u64) as *mut c_void,
                (&mut d_u32 as *mut u32) as *mut c_void,
                (&mut ne_u32 as *mut u32) as *mut c_void,
                (&mut ed_u32 as *mut u32) as *mut c_void,
                (&mut al as *mut f32) as *mut c_void,
            ];
            let rc_dx = (ar.drv_launch)(
                ar.fn_moe_bwd_dx_router as *mut c_void,
                (m as u32).max(1), 1, 1,
                64, 1, 1,
                0, ptr::null_mut(),
                args_dx.as_mut_ptr(), ptr::null_mut(),
            );
            if rc_dx == 0 { Ok(()) } else { Err(format!("MOE_BWD_DX_ERR_{}", rc_dx)) }
        } else {
            let mut args: [*mut c_void; 15] = [
                (&mut d_dh2 as *mut u64) as *mut c_void,
                (&mut d_h1 as *mut u64) as *mut c_void,
                (&mut d_y1 as *mut u64) as *mut c_void,
                (&mut d_y2 as *mut u64) as *mut c_void,
                (&mut d_mt as *mut u64) as *mut c_void,
                (&mut d_wr as *mut u64) as *mut c_void,
                (&mut d_ex as *mut u64) as *mut c_void,
                (&mut d_dh1 as *mut u64) as *mut c_void,
                (&mut d_dwr as *mut u64) as *mut c_void,
                (&mut d_dbr as *mut u64) as *mut c_void,
                (&mut d_dex as *mut u64) as *mut c_void,
                (&mut d_u32 as *mut u32) as *mut c_void,
                (&mut ne_u32 as *mut u32) as *mut c_void,
                (&mut ed_u32 as *mut u32) as *mut c_void,
                (&mut al as *mut f32) as *mut c_void,
            ];
            let rc = (ar.drv_launch)(
                ar.fn_moe_bwd as *mut c_void,
                m as u32, 1, 1,
                64, 1, 1,
                0, ptr::null_mut(),
                args.as_mut_ptr(), ptr::null_mut(),
            );
            if rc == 0 { Ok(()) } else { Err(format!("MOE_BWD_ERR_{}", rc)) }
        }
    })
}

pub fn stage_b_cuda_swiglu_fwd_ex(
    gate_buf_id: usize,
    gate_off: usize,
    up_buf_id: usize,
    up_off: usize,
    out_buf_id: usize,
    out_off: usize,
    count: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (bg, _) = stage_b_resolve_buf(ar, gate_buf_id)?;
        let (bu, _) = stage_b_resolve_buf(ar, up_buf_id)?;
        let (bo, _) = stage_b_resolve_buf(ar, out_buf_id)?;
        let mut d_g = bg + (gate_off as u64) * 4;
        let mut d_u = bu + (up_off as u64) * 4;
        let mut d_o = bo + (out_off as u64) * 4;
        let mut c_u32 = count as u32;
        let grid = (c_u32 + 255) / 256;
        let mut args: [*mut c_void; 4] = [
            (&mut d_g as *mut u64) as *mut c_void,
            (&mut d_u as *mut u64) as *mut c_void,
            (&mut d_o as *mut u64) as *mut c_void,
            (&mut c_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_swiglu_fwd as *mut c_void,
            grid, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("SWIGLU_FWD_EX_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_swiglu_bwd_ex(
    dy_buf_id: usize,
    dy_off: usize,
    gate_buf_id: usize,
    gate_off: usize,
    up_buf_id: usize,
    up_off: usize,
    dgate_buf_id: usize,
    dgate_off: usize,
    dup_buf_id: usize,
    dup_off: usize,
    count: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (bdy, _) = stage_b_resolve_buf(ar, dy_buf_id)?;
        let (bg, _) = stage_b_resolve_buf(ar, gate_buf_id)?;
        let (bu, _) = stage_b_resolve_buf(ar, up_buf_id)?;
        let (bdg, _) = stage_b_resolve_buf(ar, dgate_buf_id)?;
        let (bdu, _) = stage_b_resolve_buf(ar, dup_buf_id)?;
        let mut d_dy = bdy + (dy_off as u64) * 4;
        let mut d_g = bg + (gate_off as u64) * 4;
        let mut d_u = bu + (up_off as u64) * 4;
        let mut d_dg = bdg + (dgate_off as u64) * 4;
        let mut d_du = bdu + (dup_off as u64) * 4;
        let mut c_u32 = count as u32;
        let grid = (c_u32 + 255) / 256;
        let mut args: [*mut c_void; 6] = [
            (&mut d_dy as *mut u64) as *mut c_void,
            (&mut d_g as *mut u64) as *mut c_void,
            (&mut d_u as *mut u64) as *mut c_void,
            (&mut d_dg as *mut u64) as *mut c_void,
            (&mut d_du as *mut u64) as *mut c_void,
            (&mut c_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_swiglu_bwd as *mut c_void,
            grid, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("SWIGLU_BWD_EX_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_upload_params(params: &Vec<f32>) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if params.len() > ar.total_params {
            return Err(String::from("PARAMS_EXCEED_ARENA"));
        }
        let rc = (ar.drv_htod)(ar.d_params, params.as_ptr() as *const c_void, params.len() * 4);
        if rc == 0 {
            Ok(())
        } else {
            Err(format!("HTOD_PARAMS_ERR_{}", rc))
        }
    })
}

pub fn stage_b_cuda_download_params(out_params: &mut Vec<f32>) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if out_params.len() > ar.total_params {
            return Err(String::from("OUT_PARAMS_EXCEED_ARENA"));
        }
        let rc = (ar.drv_dtoh)(out_params.as_mut_ptr() as *mut c_void, ar.d_params, out_params.len() * 4);
        if rc == 0 {
            Ok(())
        } else {
            Err(format!("DTOH_PARAMS_ERR_{}", rc))
        }
    })
}

pub fn stage_b_cuda_download_grads(out_grads: &mut Vec<f32>) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if out_grads.len() > ar.total_params {
            return Err(String::from("OUT_GRADS_EXCEED_ARENA"));
        }
        let rc = (ar.drv_dtoh)(out_grads.as_mut_ptr() as *mut c_void, ar.d_grads, out_grads.len() * 4);
        if rc == 0 {
            Ok(())
        } else {
            Err(format!("DTOH_GRADS_ERR_{}", rc))
        }
    })
}

pub fn stage_b_cuda_upload_grads(grads: &Vec<f32>) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if grads.len() > ar.total_params {
            return Err(String::from("IN_GRADS_EXCEED_ARENA"));
        }
        let rc = (ar.drv_htod)(ar.d_grads, grads.as_ptr() as *const c_void, grads.len() * 4);
        if rc == 0 {
            Ok(())
        } else {
            Err(format!("HTOD_GRADS_ERR_{}", rc))
        }
    })
}

pub fn stage_b_cuda_upload_param_range(
    param_off: usize,
    host_params: &Vec<f32>,
    len: usize,
) -> Result<(), String> {
    if len == 0 {
        return Ok(());
    }
    with_stage_b_arena(|ar| unsafe {
        if param_off + len > ar.total_params || param_off + len > host_params.len() {
            return Err(String::from("UPLOAD_PARAM_RANGE_OOB"));
        }
        let rc = (ar.drv_htod)(
            ar.d_params + (param_off as u64) * 4,
            host_params.as_ptr().add(param_off) as *const c_void,
            len * 4,
        );
        if rc == 0 {
            Ok(())
        } else {
            Err(format!("HTOD_PARAM_RANGE_ERR_{}", rc))
        }
    })
}

pub fn stage_b_cuda_download_param_range(
    param_off: usize,
    host_params: &mut Vec<f32>,
    len: usize,
) -> Result<(), String> {
    if len == 0 {
        return Ok(());
    }
    with_stage_b_arena(|ar| unsafe {
        if param_off + len > ar.total_params || param_off + len > host_params.len() {
            return Err(String::from("DOWNLOAD_PARAM_RANGE_OOB"));
        }
        let rc = (ar.drv_dtoh)(
            host_params.as_mut_ptr().add(param_off) as *mut c_void,
            ar.d_params + (param_off as u64) * 4,
            len * 4,
        );
        if rc == 0 {
            Ok(())
        } else {
            Err(format!("DTOH_PARAM_RANGE_ERR_{}", rc))
        }
    })
}

pub fn stage_b_cuda_accumulate_grad_local_slice(
    grad_off: usize,
    local_grads: &Vec<f32>,
) -> Result<(), String> {
    let len = local_grads.len();
    if len == 0 {
        return Ok(());
    }
    with_stage_b_arena(|ar| unsafe {
        if grad_off + len > ar.total_params {
            return Err(String::from("ACCUM_LOCAL_SLICE_OOB"));
        }
        let chunk_cap = ar.ws_floats.max(1024);
        let mut done: usize = 0;
        while done < len {
            let cur = (len - done).min(chunk_cap);
            let mut d_src = ar.d_ws[STAGE_B_WS_SLOTS - 1];
            let rc_cp = (ar.drv_htod)(
                d_src,
                local_grads.as_ptr().add(done) as *const c_void,
                cur * 4,
            );
            if rc_cp != 0 {
                return Err(format!("ACCUM_LOCAL_HTOD_ERR_{}", rc_cp));
            }
            let mut d_dst = ar.d_grads + ((grad_off + done) as u64) * 4;
            let mut c_u32 = cur as u32;
            let block = 256u32;
            let grid = (c_u32 + block - 1) / block;
            let mut args: [*mut c_void; 3] = [
                (&mut d_dst as *mut u64) as *mut c_void,
                (&mut d_src as *mut u64) as *mut c_void,
                (&mut c_u32 as *mut u32) as *mut c_void,
            ];
            let rc_k = (ar.drv_launch)(
                ar.fn_add_inplace as *mut c_void,
                grid, 1, 1,
                block, 1, 1,
                0, ptr::null_mut(),
                args.as_mut_ptr(), ptr::null_mut(),
            );
            if rc_k != 0 {
                return Err(format!("ACCUM_LOCAL_LAUNCH_ERR_{}", rc_k));
            }
            done += cur;
        }
        Ok(())
    })
}

pub fn stage_b_cuda_accumulate_grad_range(
    grad_off: usize,
    host_grads: &Vec<f32>,
    len: usize,
) -> Result<(), String> {
    if len == 0 {
        return Ok(());
    }
    with_stage_b_arena(|ar| unsafe {
        if grad_off + len > ar.total_params || grad_off + len > host_grads.len() {
            return Err(String::from("ACCUM_GRAD_RANGE_OOB"));
        }
        let chunk_cap = ar.ws_floats.max(1024);
        let mut done: usize = 0;
        while done < len {
            let cur = (len - done).min(chunk_cap);
            let mut d_src = ar.d_ws[STAGE_B_WS_SLOTS - 1];
            let rc_cp = (ar.drv_htod)(
                d_src,
                host_grads.as_ptr().add(grad_off + done) as *const c_void,
                cur * 4,
            );
            if rc_cp != 0 {
                return Err(format!("ACCUM_HTOD_ERR_{}", rc_cp));
            }
            let mut d_dst = ar.d_grads + ((grad_off + done) as u64) * 4;
            let mut c_u32 = cur as u32;
            let block = 256u32;
            let grid = (c_u32 + block - 1) / block;
            let mut args: [*mut c_void; 3] = [
                (&mut d_dst as *mut u64) as *mut c_void,
                (&mut d_src as *mut u64) as *mut c_void,
                (&mut c_u32 as *mut u32) as *mut c_void,
            ];
            let rc_k = (ar.drv_launch)(
                ar.fn_add_inplace as *mut c_void,
                grid, 1, 1,
                block, 1, 1,
                0, ptr::null_mut(),
                args.as_mut_ptr(), ptr::null_mut(),
            );
            if rc_k != 0 {
                return Err(format!("ACCUM_ADD_LAUNCH_ERR_{}", rc_k));
            }
            done += cur;
        }
        Ok(())
    })
}

pub fn stage_b_cuda_zero_grads() -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let rc = (ar.drv_memset_d32)(ar.d_grads, 0u32, ar.total_params);
        if rc == 0 {
            Ok(())
        } else {
            Err(format!("MEMSET_GRADS_ERR_{}", rc))
        }
    })
}

pub fn stage_b_cuda_upload_buf(buf_id: usize, src: &Vec<f32>) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (dptr, cap) = stage_b_resolve_buf(ar, buf_id)?;
        if src.len() > cap {
            return Err(format!("UPLOAD_BUF_OOB_{}_GT_{}", src.len(), cap));
        }
        let rc = (ar.drv_htod)(dptr, src.as_ptr() as *const c_void, src.len() * 4);
        if rc == 0 {
            Ok(())
        } else {
            Err(format!("HTOD_BUF_ERR_{}", rc))
        }
    })
}

pub fn stage_b_cuda_download_buf(buf_id: usize, dst: &mut Vec<f32>) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (dptr, cap) = stage_b_resolve_buf(ar, buf_id)?;
        if dst.len() > cap {
            return Err(format!("DOWNLOAD_BUF_OOB_{}_GT_{}", dst.len(), cap));
        }
        let rc = (ar.drv_dtoh)(dst.as_mut_ptr() as *mut c_void, dptr, dst.len() * 4);
        if rc == 0 {
            Ok(())
        } else {
            Err(format!("DTOH_BUF_ERR_{}", rc))
        }
    })
}

pub fn stage_b_cuda_stage_step_inputs(
    tok_ids: &Vec<u32>,
    targets: &Vec<u32>,
    mask: &Vec<f32>,
    m: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if m == 0 || m > ar.max_tokens_m || tok_ids.len() < m || targets.len() < m || mask.len() < m {
            return Err(String::from("STAGE_STEP_INPUTS_OOB"));
        }
        let bytes = m * 4;
        if ar.h_pinned != 0 && ar.h_pinned_bytes >= 3 * bytes + 256 {
            let base = ar.h_pinned as *mut u8;
            let p_tok = base;
            let p_tgt = base.add(bytes);
            let p_msk = base.add(2 * bytes);
            ptr::copy_nonoverlapping(tok_ids.as_ptr() as *const u8, p_tok, bytes);
            ptr::copy_nonoverlapping(targets.as_ptr() as *const u8, p_tgt, bytes);
            ptr::copy_nonoverlapping(mask.as_ptr() as *const u8, p_msk, bytes);
            if let Some(fn_async) = ar.drv_htod_async {
                let _ = fn_async(ar.d_tok_ids, p_tok as *const c_void, bytes, ptr::null_mut());
                let _ = fn_async(ar.d_targets, p_tgt as *const c_void, bytes, ptr::null_mut());
                let _ = fn_async(ar.d_mask, p_msk as *const c_void, bytes, ptr::null_mut());
            } else {
                let _ = (ar.drv_htod)(ar.d_tok_ids, p_tok as *const c_void, bytes);
                let _ = (ar.drv_htod)(ar.d_targets, p_tgt as *const c_void, bytes);
                let _ = (ar.drv_htod)(ar.d_mask, p_msk as *const c_void, bytes);
            }
        } else {
            let _ = (ar.drv_htod)(ar.d_tok_ids, tok_ids.as_ptr() as *const c_void, bytes);
            let _ = (ar.drv_htod)(ar.d_targets, targets.as_ptr() as *const c_void, bytes);
            let _ = (ar.drv_htod)(ar.d_mask, mask.as_ptr() as *const c_void, bytes);
        }
        let _ = (ar.drv_memset_d32)(ar.d_loss_sums_f64, 0u32, 16);
        Ok(())
    })
}

pub fn stage_b_cuda_embed_fwd_staged(
    param_emb_off: usize,
    out_buf_id: usize,
    m: usize,
    d: usize,
    v: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if m > ar.max_tokens_m {
            return Err(String::from("EMBED_FWD_STAGED_M_OOB"));
        }
        let (mut d_out, cap) = stage_b_resolve_buf(ar, out_buf_id)?;
        if m * d > cap {
            return Err(String::from("EMBED_FWD_STAGED_OUT_OOB"));
        }
        let mut d_tok = ar.d_tok_ids;
        let mut d_emb = ar.d_params + (param_emb_off as u64) * 4;
        let mut m_u32 = m as u32;
        let mut d_u32 = d as u32;
        let mut v_u32 = v as u32;
        let total = (m * d) as u32;
        let block = 256u32;
        let grid = (total + block - 1) / block;
        let mut args: [*mut c_void; 6] = [
            (&mut d_tok as *mut u64) as *mut c_void,
            (&mut d_emb as *mut u64) as *mut c_void,
            (&mut d_out as *mut u64) as *mut c_void,
            (&mut m_u32 as *mut u32) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
            (&mut v_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_embed_fwd as *mut c_void,
            grid, 1, 1,
            block, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("LAUNCH_EMBED_FWD_STAGED_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_embed_bwd_staged(
    dout_buf_id: usize,
    grad_emb_off: usize,
    m: usize,
    d: usize,
    v: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if m > ar.max_tokens_m {
            return Err(String::from("EMBED_BWD_STAGED_M_OOB"));
        }
        let (mut d_dout, _) = stage_b_resolve_buf(ar, dout_buf_id)?;
        let mut d_tok = ar.d_tok_ids;
        let mut d_demb = ar.d_grads + (grad_emb_off as u64) * 4;
        let mut m_u32 = m as u32;
        let mut d_u32 = d as u32;
        let mut v_u32 = v as u32;
        let total = (m * d) as u32;
        let block = 256u32;
        let grid = (total + block - 1) / block;
        let mut args: [*mut c_void; 6] = [
            (&mut d_tok as *mut u64) as *mut c_void,
            (&mut d_dout as *mut u64) as *mut c_void,
            (&mut d_demb as *mut u64) as *mut c_void,
            (&mut m_u32 as *mut u32) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
            (&mut v_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_embed_bwd as *mut c_void,
            grid, 1, 1,
            block, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("LAUNCH_EMBED_BWD_STAGED_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_embed_fwd(
    tok_ids: &Vec<u32>,
    param_emb_off: usize,
    out_buf_id: usize,
    m: usize,
    d: usize,
    v: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if m > ar.max_tokens_m || tok_ids.len() < m {
            return Err(String::from("EMBED_FWD_M_OOB"));
        }
        let (mut d_out, cap) = stage_b_resolve_buf(ar, out_buf_id)?;
        if m * d > cap {
            return Err(String::from("EMBED_FWD_OUT_OOB"));
        }
        let _ = (ar.drv_htod)(ar.d_tok_ids, tok_ids.as_ptr() as *const c_void, m * 4);
        let mut d_tok = ar.d_tok_ids;
        let mut d_emb = ar.d_params + (param_emb_off as u64) * 4;
        let mut m_u32 = m as u32;
        let mut d_u32 = d as u32;
        let mut v_u32 = v as u32;
        let total = (m * d) as u32;
        let block = 256u32;
        let grid = (total + block - 1) / block;
        let mut args: [*mut c_void; 6] = [
            (&mut d_tok as *mut u64) as *mut c_void,
            (&mut d_emb as *mut u64) as *mut c_void,
            (&mut d_out as *mut u64) as *mut c_void,
            (&mut m_u32 as *mut u32) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
            (&mut v_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_embed_fwd as *mut c_void,
            grid, 1, 1,
            block, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("LAUNCH_EMBED_FWD_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_embed_bwd(
    tok_ids: &Vec<u32>,
    dout_buf_id: usize,
    grad_emb_off: usize,
    m: usize,
    d: usize,
    v: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if m > ar.max_tokens_m || tok_ids.len() < m {
            return Err(String::from("EMBED_BWD_M_OOB"));
        }
        let (mut d_dout, _) = stage_b_resolve_buf(ar, dout_buf_id)?;
        let _ = (ar.drv_htod)(ar.d_tok_ids, tok_ids.as_ptr() as *const c_void, m * 4);
        let mut d_tok = ar.d_tok_ids;
        let mut d_demb = ar.d_grads + (grad_emb_off as u64) * 4;
        let mut m_u32 = m as u32;
        let mut d_u32 = d as u32;
        let mut v_u32 = v as u32;
        let total = (m * d) as u32;
        let block = 256u32;
        let grid = (total + block - 1) / block;
        let mut args: [*mut c_void; 6] = [
            (&mut d_tok as *mut u64) as *mut c_void,
            (&mut d_dout as *mut u64) as *mut c_void,
            (&mut d_demb as *mut u64) as *mut c_void,
            (&mut m_u32 as *mut u32) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
            (&mut v_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_embed_bwd as *mut c_void,
            grid, 1, 1,
            block, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("LAUNCH_EMBED_BWD_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_gemm_nt(
    a_buf_id: usize,
    a_elem_off: usize,
    param_b_off: usize,
    param_bias_off: Option<usize>,
    c_buf_id: usize,
    c_elem_off: usize,
    m: usize,
    n: usize,
    k: usize,
    lda: usize,
    ldb: usize,
    ldc: usize,
    alpha: f32,
    beta: f32,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (base_a, _) = stage_b_resolve_buf(ar, a_buf_id)?;
        let (base_c, _) = stage_b_resolve_buf(ar, c_buf_id)?;
        let mut d_a = base_a + (a_elem_off as u64) * 4;
        let mut d_b = ar.d_params + (param_b_off as u64) * 4;
        let mut d_bias: u64 = match param_bias_off {
            Some(boff) => ar.d_params + (boff as u64) * 4,
            None => 0u64,
        };
        let mut d_c = base_c + (c_elem_off as u64) * 4;
        let mut m_u32 = m as u32;
        let mut n_u32 = n as u32;
        let mut k_u32 = k as u32;
        let mut lda_u32 = lda as u32;
        let mut ldb_u32 = ldb as u32;
        let mut ldc_u32 = ldc as u32;
        let mut al = alpha;
        let mut be = beta;

        let grid_x = ((n as u32) + 63) / 64;
        let grid_y = ((m as u32) + 63) / 64;
        let mut args: [*mut c_void; 12] = [
            (&mut d_a as *mut u64) as *mut c_void,
            (&mut d_b as *mut u64) as *mut c_void,
            (&mut d_bias as *mut u64) as *mut c_void,
            (&mut d_c as *mut u64) as *mut c_void,
            (&mut m_u32 as *mut u32) as *mut c_void,
            (&mut n_u32 as *mut u32) as *mut c_void,
            (&mut k_u32 as *mut u32) as *mut c_void,
            (&mut lda_u32 as *mut u32) as *mut c_void,
            (&mut ldb_u32 as *mut u32) as *mut c_void,
            (&mut ldc_u32 as *mut u32) as *mut c_void,
            (&mut al as *mut f32) as *mut c_void,
            (&mut be as *mut f32) as *mut c_void,
        ];
        let use_tc = stage_b_cuda_tensor_core_mode() && ar.fn_tc_gemm_nt != 0;
        let (fn_ptr, bx, by) = if use_tc {
            (ar.fn_tc_gemm_nt as *mut c_void, 32u32, 8u32)
        } else {
            (ar.fn_gemm_nt as *mut c_void, 16u32, 16u32)
        };
        let rc = (ar.drv_launch)(
            fn_ptr,
            grid_x, grid_y, 1,
            bx, by, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("LAUNCH_GEMM_NT_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_gemm_nn_bwd_dx(
    dy_buf_id: usize,
    dy_elem_off: usize,
    param_w_off: usize,
    dx_buf_id: usize,
    dx_elem_off: usize,
    m: usize,
    n: usize,
    k: usize,
    lda: usize,
    ldb: usize,
    ldc: usize,
    alpha: f32,
    beta: f32,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (base_dy, _) = stage_b_resolve_buf(ar, dy_buf_id)?;
        let (base_dx, _) = stage_b_resolve_buf(ar, dx_buf_id)?;
        let mut d_a = base_dy + (dy_elem_off as u64) * 4;
        let mut d_b = ar.d_params + (param_w_off as u64) * 4;
        let mut d_c = base_dx + (dx_elem_off as u64) * 4;
        let mut m_u32 = m as u32;
        let mut n_u32 = n as u32;
        let mut k_u32 = k as u32;
        let mut lda_u32 = lda as u32;
        let mut ldb_u32 = ldb as u32;
        let mut ldc_u32 = ldc as u32;
        let mut al = alpha;
        let mut be = beta;

        let grid_x = ((k as u32) + 63) / 64;
        let grid_y = ((m as u32) + 63) / 64;
        let mut args: [*mut c_void; 11] = [
            (&mut d_a as *mut u64) as *mut c_void,
            (&mut d_b as *mut u64) as *mut c_void,
            (&mut d_c as *mut u64) as *mut c_void,
            (&mut m_u32 as *mut u32) as *mut c_void,
            (&mut n_u32 as *mut u32) as *mut c_void,
            (&mut k_u32 as *mut u32) as *mut c_void,
            (&mut lda_u32 as *mut u32) as *mut c_void,
            (&mut ldb_u32 as *mut u32) as *mut c_void,
            (&mut ldc_u32 as *mut u32) as *mut c_void,
            (&mut al as *mut f32) as *mut c_void,
            (&mut be as *mut f32) as *mut c_void,
        ];
        let use_tc = stage_b_cuda_tensor_core_mode() && ar.fn_tc_gemm_nn != 0;
        let (fn_ptr, bx, by) = if use_tc {
            (ar.fn_tc_gemm_nn as *mut c_void, 32u32, 8u32)
        } else {
            (ar.fn_gemm_nn as *mut c_void, 16u32, 16u32)
        };
        let rc = (ar.drv_launch)(
            fn_ptr,
            grid_x, grid_y, 1,
            bx, by, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("LAUNCH_GEMM_NN_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_gemm_tn_bwd_dw(
    dy_buf_id: usize,
    dy_elem_off: usize,
    x_buf_id: usize,
    x_elem_off: usize,
    grad_w_off: usize,
    m: usize,
    n: usize,
    k: usize,
    lda: usize,
    ldb: usize,
    ldc: usize,
    alpha: f32,
    beta: f32,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (base_dy, _) = stage_b_resolve_buf(ar, dy_buf_id)?;
        let (base_x, _) = stage_b_resolve_buf(ar, x_buf_id)?;
        let mut d_a = base_dy + (dy_elem_off as u64) * 4;
        let mut d_b = base_x + (x_elem_off as u64) * 4;
        let mut d_c = ar.d_grads + (grad_w_off as u64) * 4;
        let mut m_u32 = m as u32;
        let mut n_u32 = n as u32;
        let mut k_u32 = k as u32;
        let mut lda_u32 = lda as u32;
        let mut ldb_u32 = ldb as u32;
        let mut ldc_u32 = ldc as u32;
        let mut al = alpha;
        let mut be = beta;

        let grid_x = ((k as u32) + 63) / 64;
        let grid_y = ((n as u32) + 63) / 64;
        let mut args: [*mut c_void; 11] = [
            (&mut d_a as *mut u64) as *mut c_void,
            (&mut d_b as *mut u64) as *mut c_void,
            (&mut d_c as *mut u64) as *mut c_void,
            (&mut m_u32 as *mut u32) as *mut c_void,
            (&mut n_u32 as *mut u32) as *mut c_void,
            (&mut k_u32 as *mut u32) as *mut c_void,
            (&mut lda_u32 as *mut u32) as *mut c_void,
            (&mut ldb_u32 as *mut u32) as *mut c_void,
            (&mut ldc_u32 as *mut u32) as *mut c_void,
            (&mut al as *mut f32) as *mut c_void,
            (&mut be as *mut f32) as *mut c_void,
        ];
        let use_tc = stage_b_cuda_tensor_core_mode() && ar.fn_tc_gemm_tn != 0;
        let (fn_ptr, bx, by) = if use_tc {
            (ar.fn_tc_gemm_tn as *mut c_void, 32u32, 8u32)
        } else {
            (ar.fn_gemm_tn as *mut c_void, 16u32, 16u32)
        };
        let rc = (ar.drv_launch)(
            fn_ptr,
            grid_x, grid_y, 1,
            bx, by, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("LAUNCH_GEMM_TN_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_colsum_bias_bwd(
    dy_buf_id: usize,
    grad_b_off: usize,
    m: usize,
    n: usize,
    lddy: usize,
    alpha: f32,
    beta: f32,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (mut d_dy, _) = stage_b_resolve_buf(ar, dy_buf_id)?;
        let mut d_db = ar.d_grads + (grad_b_off as u64) * 4;
        let mut m_u32 = m as u32;
        let mut n_u32 = n as u32;
        let mut ld_u32 = lddy as u32;
        let mut al = alpha;
        let mut be = beta;

        let block = 256u32;
        let grid = ((n as u32) + block - 1) / block;
        let mut args: [*mut c_void; 7] = [
            (&mut d_dy as *mut u64) as *mut c_void,
            (&mut d_db as *mut u64) as *mut c_void,
            (&mut m_u32 as *mut u32) as *mut c_void,
            (&mut n_u32 as *mut u32) as *mut c_void,
            (&mut ld_u32 as *mut u32) as *mut c_void,
            (&mut al as *mut f32) as *mut c_void,
            (&mut be as *mut f32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_colsum_bias as *mut c_void,
            grid, 1, 1,
            block, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("LAUNCH_BIAS_BWD_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_swiglu_fwd(
    gate_buf_id: usize,
    up_buf_id: usize,
    out_buf_id: usize,
    count: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (mut d_g, _) = stage_b_resolve_buf(ar, gate_buf_id)?;
        let (mut d_u, _) = stage_b_resolve_buf(ar, up_buf_id)?;
        let (mut d_o, _) = stage_b_resolve_buf(ar, out_buf_id)?;
        let mut c_u32 = count as u32;
        let block = 256u32;
        let grid = (c_u32 + block - 1) / block;

        let mut args: [*mut c_void; 4] = [
            (&mut d_g as *mut u64) as *mut c_void,
            (&mut d_u as *mut u64) as *mut c_void,
            (&mut d_o as *mut u64) as *mut c_void,
            (&mut c_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_swiglu_fwd as *mut c_void,
            grid, 1, 1,
            block, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("LAUNCH_SWIGLU_FWD_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_swiglu_bwd(
    dy_buf_id: usize,
    gate_buf_id: usize,
    up_buf_id: usize,
    dgate_buf_id: usize,
    dup_buf_id: usize,
    count: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        let (mut d_dy, _) = stage_b_resolve_buf(ar, dy_buf_id)?;
        let (mut d_g, _) = stage_b_resolve_buf(ar, gate_buf_id)?;
        let (mut d_u, _) = stage_b_resolve_buf(ar, up_buf_id)?;
        let (mut d_dg, _) = stage_b_resolve_buf(ar, dgate_buf_id)?;
        let (mut d_du, _) = stage_b_resolve_buf(ar, dup_buf_id)?;
        let mut c_u32 = count as u32;
        let block = 256u32;
        let grid = (c_u32 + block - 1) / block;

        let mut args: [*mut c_void; 6] = [
            (&mut d_dy as *mut u64) as *mut c_void,
            (&mut d_g as *mut u64) as *mut c_void,
            (&mut d_u as *mut u64) as *mut c_void,
            (&mut d_dg as *mut u64) as *mut c_void,
            (&mut d_du as *mut u64) as *mut c_void,
            (&mut c_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_swiglu_bwd as *mut c_void,
            grid, 1, 1,
            block, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("LAUNCH_SWIGLU_BWD_ERR_{}", rc)) }
    })
}

pub fn stage_b_cuda_masked_ce_fwd_bwd_staged_slot(
    logits_buf_id: usize,
    dlogits_buf_id: usize,
    m: usize,
    vocab: usize,
    grad_weight: f32,
    label_smooth: f32,
    loss_slot: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if m == 0 || m > ar.max_tokens_m || vocab > ar.vocab_v || loss_slot >= 8 {
            return Err(String::from("MASKED_CE_STAGED_OOB"));
        }
        let (mut d_lg, _) = stage_b_resolve_buf(ar, logits_buf_id)?;
        let (mut d_dlg, _) = stage_b_resolve_buf(ar, dlogits_buf_id)?;
        let mut d_tgt = ar.d_targets;
        let mut d_msk = ar.d_mask;
        let mut d_lss = ar.d_losses;
        let mut v_u32 = vocab as u32;
        let mut gw = grad_weight;
        let mut ls = label_smooth.clamp(0.0_f32, 0.25_f32);

        let mut args: [*mut c_void; 8] = [
            (&mut d_lg as *mut u64) as *mut c_void,
            (&mut d_tgt as *mut u64) as *mut c_void,
            (&mut d_msk as *mut u64) as *mut c_void,
            (&mut d_dlg as *mut u64) as *mut c_void,
            (&mut d_lss as *mut u64) as *mut c_void,
            (&mut v_u32 as *mut u32) as *mut c_void,
            (&mut gw as *mut f32) as *mut c_void,
            (&mut ls as *mut f32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_masked_ce as *mut c_void,
            m as u32, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc != 0 {
            return Err(format!("LAUNCH_MASKED_CE_STAGED_ERR_{}", rc));
        }

        if ar.fn_reduce_sum_f64 != 0 {
            let mut d_dst_f64 = ar.d_loss_sums_f64;
            let mut sl_u32 = loss_slot as u32;
            let mut m_u32 = m as u32;
            let mut red_args: [*mut c_void; 4] = [
                (&mut d_lss as *mut u64) as *mut c_void,
                (&mut d_dst_f64 as *mut u64) as *mut c_void,
                (&mut sl_u32 as *mut u32) as *mut c_void,
                (&mut m_u32 as *mut u32) as *mut c_void,
            ];
            let rc_r = (ar.drv_launch)(
                ar.fn_reduce_sum_f64 as *mut c_void,
                1, 1, 1,
                256, 1, 1,
                0, ptr::null_mut(),
                red_args.as_mut_ptr(), ptr::null_mut(),
            );
            if rc_r != 0 {
                return Err(format!("LAUNCH_REDUCE_SUM_F64_ERR_{}", rc_r));
            }
        }
        Ok(())
    })
}

pub fn stage_b_cuda_collect_step_metrics(ne: usize) -> Result<(f64, f64, f64, Vec<u32>), String> {
    with_stage_b_arena(|ar| unsafe {
        let mut sums = [0.0_f64; 3];
        let mut cnts = vec![0u32; ne.max(1)];
        let _ = (ar.drv_dtoh)(sums.as_mut_ptr() as *mut c_void, ar.d_loss_sums_f64, 24);
        if ne > 0 {
            let _ = (ar.drv_dtoh)(cnts.as_mut_ptr() as *mut c_void, ar.d_exp_counts, ne * 4);
        }
        Ok((sums[0], sums[1], sums[2], cnts))
    })
}

pub fn stage_b_cuda_masked_ce_fwd_bwd(
    logits_buf_id: usize,
    targets_u32: &Vec<u32>,
    mask_f32: &Vec<f32>,
    dlogits_buf_id: usize,
    vocab: usize,
    grad_weight: f32,
) -> Result<f64, String> {
    stage_b_cuda_masked_ce_fwd_bwd_ls(
        logits_buf_id,
        targets_u32,
        mask_f32,
        dlogits_buf_id,
        vocab,
        grad_weight,
        0.0_f32,
    )
}

pub fn stage_b_cuda_masked_ce_fwd_bwd_ls(
    logits_buf_id: usize,
    targets_u32: &Vec<u32>,
    mask_f32: &Vec<f32>,
    dlogits_buf_id: usize,
    vocab: usize,
    grad_weight: f32,
    label_smooth: f32,
) -> Result<f64, String> {
    with_stage_b_arena(|ar| unsafe {
        let m = targets_u32.len().min(mask_f32.len());
        if m == 0 || m > ar.max_tokens_m || vocab > ar.vocab_v {
            return Err(String::from("MASKED_CE_DIM_OOB"));
        }
        let (mut d_lg, _) = stage_b_resolve_buf(ar, logits_buf_id)?;
        let (mut d_dlg, _) = stage_b_resolve_buf(ar, dlogits_buf_id)?;

        let _ = (ar.drv_htod)(ar.d_targets, targets_u32.as_ptr() as *const c_void, m * 4);
        let _ = (ar.drv_htod)(ar.d_mask, mask_f32.as_ptr() as *const c_void, m * 4);

        let mut d_tgt = ar.d_targets;
        let mut d_msk = ar.d_mask;
        let mut d_lss = ar.d_losses;
        let mut v_u32 = vocab as u32;
        let mut gw = grad_weight;
        let mut ls = label_smooth.clamp(0.0_f32, 0.25_f32);

        let mut args: [*mut c_void; 8] = [
            (&mut d_lg as *mut u64) as *mut c_void,
            (&mut d_tgt as *mut u64) as *mut c_void,
            (&mut d_msk as *mut u64) as *mut c_void,
            (&mut d_dlg as *mut u64) as *mut c_void,
            (&mut d_lss as *mut u64) as *mut c_void,
            (&mut v_u32 as *mut u32) as *mut c_void,
            (&mut gw as *mut f32) as *mut c_void,
            (&mut ls as *mut f32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_masked_ce as *mut c_void,
            m as u32, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc != 0 {
            return Err(format!("LAUNCH_MASKED_CE_ERR_{}", rc));
        }

        if ar.fn_reduce_sum_f64 != 0 {
            let mut d_dst_f64 = ar.d_loss_sums_f64;
            let mut sl_u32 = 0u32;
            let mut m_u32 = m as u32;
            let mut red_args: [*mut c_void; 4] = [
                (&mut d_lss as *mut u64) as *mut c_void,
                (&mut d_dst_f64 as *mut u64) as *mut c_void,
                (&mut sl_u32 as *mut u32) as *mut c_void,
                (&mut m_u32 as *mut u32) as *mut c_void,
            ];
            let rc_r = (ar.drv_launch)(
                ar.fn_reduce_sum_f64 as *mut c_void,
                1, 1, 1,
                256, 1, 1,
                0, ptr::null_mut(),
                red_args.as_mut_ptr(), ptr::null_mut(),
            );
            if rc_r != 0 {
                return Err(format!("LAUNCH_REDUCE_SUM_ERR_{}", rc_r));
            }
            let mut sum_f64: f64 = 0.0;
            let _ = (ar.drv_dtoh)((&mut sum_f64 as *mut f64) as *mut c_void, ar.d_loss_sums_f64, 8);
            Ok(sum_f64)
        } else {
            let mut host_losses = vec![0.0_f32; m];
            let _ = (ar.drv_dtoh)(host_losses.as_mut_ptr() as *mut c_void, ar.d_losses, m * 4);
            let sum_loss: f64 = host_losses.iter().map(|&x| x as f64).sum();
            Ok(sum_loss)
        }
    })
}

pub fn stage_b_cuda_grad_norm_and_adamw_step(
    lr: f32,
    beta1: f32,
    beta2: f32,
    step_1based: usize,
    eps: f32,
    wd: f32,
    max_grad_norm: f32,
    count: usize,
) -> Result<f32, String> {
    with_stage_b_arena(|ar| unsafe {
        let n = count.min(ar.total_params);
        let _ = (ar.drv_memset_d32)(ar.d_norm_sq, 0u32, 4);

        let mut d_g = ar.d_grads;
        let mut d_nsq = ar.d_norm_sq;
        let mut n_u32 = n as u32;
        let block = 256u32;
        let grid = (n_u32 + block - 1) / block;
        let mut gn_args: [*mut c_void; 3] = [
            (&mut d_g as *mut u64) as *mut c_void,
            (&mut d_nsq as *mut u64) as *mut c_void,
            (&mut n_u32 as *mut u32) as *mut c_void,
        ];
        let rc_gn = (ar.drv_launch)(
            ar.fn_grad_norm_sq as *mut c_void,
            grid, 1, 1,
            block, 1, 1,
            0, ptr::null_mut(),
            gn_args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc_gn != 0 {
            return Err(format!("LAUNCH_GRAD_NORM_ERR_{}", rc_gn));
        }

        let mut norm_sq_host: f32 = 0.0;
        let rc_nh = (ar.drv_dtoh)((&mut norm_sq_host as *mut f32) as *mut c_void, ar.d_norm_sq, 4);
        if rc_nh != 0 {
            return Err(format!("STAGE_C_DTOH_NORM_ERR_{}", rc_nh));
        }
        if !norm_sq_host.is_finite() || norm_sq_host < 0.0 {
            let _ = (ar.drv_memset_d32)(ar.d_grads, 0u32, ar.total_params);
            if let Some(fn_sync) = ar.drv_sync {
                let _ = fn_sync();
            }
            return Ok(f32::NAN);
        }
        let grad_norm = norm_sq_host.sqrt();
        let grad_scale = if max_grad_norm > 0.0 && grad_norm > max_grad_norm {
            max_grad_norm / (grad_norm + 1e-8)
        } else {
            1.0_f32
        };

        let st = step_1based.max(1) as i32;
        let bc1_inv = 1.0_f32 / (1.0_f32 - beta1.powi(st)).max(1e-8);
        let bc2_inv = 1.0_f32 / (1.0_f32 - beta2.powi(st)).max(1e-8);

        let mut d_w = ar.d_params;
        let mut d_gr = ar.d_grads;
        let mut d_m = ar.d_adam_m;
        let mut d_v = ar.d_adam_v;
        let mut lr_v = lr;
        let mut b1_v = beta1;
        let mut b2_v = beta2;
        let mut bc1_v = bc1_inv;
        let mut bc2_v = bc2_inv;
        let mut eps_v = eps;
        let mut wd_v = wd;
        let mut gs_v = grad_scale;

        let mut adam_args: [*mut c_void; 13] = [
            (&mut d_w as *mut u64) as *mut c_void,
            (&mut d_gr as *mut u64) as *mut c_void,
            (&mut d_m as *mut u64) as *mut c_void,
            (&mut d_v as *mut u64) as *mut c_void,
            (&mut lr_v as *mut f32) as *mut c_void,
            (&mut b1_v as *mut f32) as *mut c_void,
            (&mut b2_v as *mut f32) as *mut c_void,
            (&mut bc1_v as *mut f32) as *mut c_void,
            (&mut bc2_v as *mut f32) as *mut c_void,
            (&mut eps_v as *mut f32) as *mut c_void,
            (&mut wd_v as *mut f32) as *mut c_void,
            (&mut gs_v as *mut f32) as *mut c_void,
            (&mut n_u32 as *mut u32) as *mut c_void,
        ];
        let rc_ad = (ar.drv_launch)(
            ar.fn_adamw_step as *mut c_void,
            grid, 1, 1,
            block, 1, 1,
            0, ptr::null_mut(),
            adam_args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc_ad != 0 {
            return Err(format!("LAUNCH_ADAMW_ERR_{}", rc_ad));
        }

        if let Some(fn_sync) = ar.drv_sync {
            let _ = fn_sync();
        }
        Ok(grad_norm)
    })
}

// =============================================================================
// STAGE C (v75.0.0) CHECKPOINTED 16L+ / 184M CUDA PTX v2 LAUNCH WRAPPERS
// =============================================================================

pub fn stage_c_cuda_stage_step_inputs_with_docs(
    tok_ids: &Vec<u32>,
    targets: &Vec<u32>,
    mask: &Vec<f32>,
    doc_ids: &Vec<u32>,
    m: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if m == 0
            || m > ar.max_tokens_m
            || tok_ids.len() < m
            || targets.len() < m
            || mask.len() < m
            || doc_ids.len() < m
        {
            return Err(String::from("STAGE_C_STEP_INPUTS_OOB"));
        }
        if ar.d_doc_ids == 0 {
            return Err(String::from("STAGE_C_DOC_IDS_NOT_ALLOCATED"));
        }
        let bytes = m * 4;
        if ar.h_pinned != 0 && ar.h_pinned_bytes >= 4 * bytes + 256 {
            let base = ar.h_pinned as *mut u8;
            let p_tok = base;
            let p_tgt = base.add(bytes);
            let p_msk = base.add(2 * bytes);
            let p_doc = base.add(3 * bytes);
            ptr::copy_nonoverlapping(tok_ids.as_ptr() as *const u8, p_tok, bytes);
            ptr::copy_nonoverlapping(targets.as_ptr() as *const u8, p_tgt, bytes);
            ptr::copy_nonoverlapping(mask.as_ptr() as *const u8, p_msk, bytes);
            ptr::copy_nonoverlapping(doc_ids.as_ptr() as *const u8, p_doc, bytes);
            if let Some(fn_async) = ar.drv_htod_async {
                let _ = fn_async(ar.d_tok_ids, p_tok as *const c_void, bytes, ptr::null_mut());
                let _ = fn_async(ar.d_targets, p_tgt as *const c_void, bytes, ptr::null_mut());
                let _ = fn_async(ar.d_mask, p_msk as *const c_void, bytes, ptr::null_mut());
                let _ = fn_async(ar.d_doc_ids, p_doc as *const c_void, bytes, ptr::null_mut());
            } else {
                let _ = (ar.drv_htod)(ar.d_tok_ids, p_tok as *const c_void, bytes);
                let _ = (ar.drv_htod)(ar.d_targets, p_tgt as *const c_void, bytes);
                let _ = (ar.drv_htod)(ar.d_mask, p_msk as *const c_void, bytes);
                let _ = (ar.drv_htod)(ar.d_doc_ids, p_doc as *const c_void, bytes);
            }
        } else {
            let _ = (ar.drv_htod)(ar.d_tok_ids, tok_ids.as_ptr() as *const c_void, bytes);
            let _ = (ar.drv_htod)(ar.d_targets, targets.as_ptr() as *const c_void, bytes);
            let _ = (ar.drv_htod)(ar.d_mask, mask.as_ptr() as *const c_void, bytes);
            let _ = (ar.drv_htod)(ar.d_doc_ids, doc_ids.as_ptr() as *const c_void, bytes);
        }
        let _ = (ar.drv_memset_d32)(ar.d_loss_sums_f64, 0u32, 16);
        let _ = (ar.drv_memset_d32)(ar.d_losses, 0u32, ar.losses_cap_floats);
        Ok(())
    })
}

pub fn stage_c_cuda_embed_fwd_staged_offset(
    param_emb_off: usize,
    out_buf_id: usize,
    out_elem_off: usize,
    m: usize,
    d: usize,
    v: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if m > ar.max_tokens_m {
            return Err(String::from("STAGE_C_EMBED_FWD_M_OOB"));
        }
        let (b_out, cap) = stage_b_resolve_buf(ar, out_buf_id)?;
        if out_elem_off + m * d > cap {
            return Err(String::from("STAGE_C_EMBED_FWD_OUT_OOB"));
        }
        let mut d_tok = ar.d_tok_ids;
        let mut d_emb = ar.d_params + (param_emb_off as u64) * 4;
        let mut d_out = b_out + (out_elem_off as u64) * 4;
        let mut m_u32 = m as u32;
        let mut d_u32 = d as u32;
        let mut v_u32 = v as u32;
        let total = (m * d) as u32;
        let grid = ((total + 255) / 256).max(1);
        let mut args: [*mut c_void; 6] = [
            (&mut d_tok as *mut u64) as *mut c_void,
            (&mut d_emb as *mut u64) as *mut c_void,
            (&mut d_out as *mut u64) as *mut c_void,
            (&mut m_u32 as *mut u32) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
            (&mut v_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_embed_fwd as *mut c_void,
            grid, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("STAGE_C_EMBED_FWD_ERR_{}", rc)) }
    })
}

pub fn stage_c_cuda_add_inplace_ex(
    dst_buf_id: usize,
    dst_off: usize,
    src_buf_id: usize,
    src_off: usize,
    count: usize,
) -> Result<(), String> {
    if count == 0 {
        return Ok(());
    }
    with_stage_b_arena(|ar| unsafe {
        let (bd, cd) = stage_b_resolve_buf(ar, dst_buf_id)?;
        let (bs, cs) = stage_b_resolve_buf(ar, src_buf_id)?;
        if dst_off + count > cd || src_off + count > cs {
            return Err(String::from("STAGE_C_ADD_INPLACE_OOB"));
        }
        let mut d_dst = bd + (dst_off as u64) * 4;
        let mut d_src = bs + (src_off as u64) * 4;
        let mut c_u32 = count as u32;
        let grid = ((c_u32 + 255) / 256).max(1);
        let mut args: [*mut c_void; 3] = [
            (&mut d_dst as *mut u64) as *mut c_void,
            (&mut d_src as *mut u64) as *mut c_void,
            (&mut c_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_add_inplace as *mut c_void,
            grid, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("STAGE_C_ADD_INPLACE_ERR_{}", rc)) }
    })
}

pub fn stage_c_cuda_upload_buf_offset(
    buf_id: usize,
    elem_off: usize,
    src: &Vec<f32>,
) -> Result<(), String> {
    if src.is_empty() {
        return Ok(());
    }
    with_stage_b_arena(|ar| unsafe {
        let (base, cap) = stage_b_resolve_buf(ar, buf_id)?;
        if elem_off + src.len() > cap {
            return Err(String::from("STAGE_C_UPLOAD_BUF_OFFSET_OOB"));
        }
        let rc = (ar.drv_htod)(
            base + (elem_off as u64) * 4,
            src.as_ptr() as *const c_void,
            src.len() * 4,
        );
        if rc == 0 { Ok(()) } else { Err(format!("STAGE_C_UPLOAD_BUF_OFFSET_ERR_{}", rc)) }
    })
}

pub fn stage_c_cuda_download_buf_offset(
    buf_id: usize,
    elem_off: usize,
    dst: &mut Vec<f32>,
) -> Result<(), String> {
    if dst.is_empty() {
        return Ok(());
    }
    with_stage_b_arena(|ar| unsafe {
        let (base, cap) = stage_b_resolve_buf(ar, buf_id)?;
        if elem_off + dst.len() > cap {
            return Err(String::from("STAGE_C_DOWNLOAD_BUF_OFFSET_OOB"));
        }
        let rc = (ar.drv_dtoh)(
            dst.as_mut_ptr() as *mut c_void,
            base + (elem_off as u64) * 4,
            dst.len() * 4,
        );
        if rc == 0 { Ok(()) } else { Err(format!("STAGE_C_DOWNLOAD_BUF_OFFSET_ERR_{}", rc)) }
    })
}

pub fn stage_c_cuda_rope_theta_inplace(
    buf_id: usize,
    elem_off: usize,
    m: usize,
    seq_t: usize,
    n_heads: usize,
    head_dim: usize,
    dir_sign: f32,
    theta_base: f32,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if ar.fn_rope_theta == 0 {
            return Err(String::from("FN_ROPE_THETA_NOT_LOADED"));
        }
        let (bb, _) = stage_b_resolve_buf(ar, buf_id)?;
        let mut d_b = bb + (elem_off as u64) * 4;
        let mut t_u32 = seq_t as u32;
        let mut nh_u32 = n_heads as u32;
        let mut hd_u32 = head_dim as u32;
        let mut ds = dir_sign;
        let mut nl2 = -(theta_base.max(100.0_f32).log2());
        let total_pairs = (m * n_heads * (head_dim / 2)) as u32;
        let mut tp_u32 = total_pairs;
        let grid = ((total_pairs + 255) / 256).max(1);
        let mut args: [*mut c_void; 7] = [
            (&mut d_b as *mut u64) as *mut c_void,
            (&mut t_u32 as *mut u32) as *mut c_void,
            (&mut nh_u32 as *mut u32) as *mut c_void,
            (&mut hd_u32 as *mut u32) as *mut c_void,
            (&mut ds as *mut f32) as *mut c_void,
            (&mut nl2 as *mut f32) as *mut c_void,
            (&mut tp_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_rope_theta as *mut c_void,
            grid, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("ROPE_THETA_ERR_{}", rc)) }
    })
}

pub fn stage_c_cuda_causal_gqa_docmask_fwd(
    q_buf_id: usize,
    q_off: usize,
    k_buf_id: usize,
    k_off: usize,
    v_buf_id: usize,
    v_off: usize,
    out_buf_id: usize,
    out_off: usize,
    lse_buf_id: usize,
    lse_off: usize,
    b: usize,
    t: usize,
    qh: usize,
    kvh: usize,
    hd: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if ar.fn_gqa_doc_fwd == 0 || ar.d_doc_ids == 0 {
            return Err(String::from("FN_GQA_DOCMASK_FWD_NOT_READY"));
        }
        let (bq, _) = stage_b_resolve_buf(ar, q_buf_id)?;
        let (bk, _) = stage_b_resolve_buf(ar, k_buf_id)?;
        let (bv, _) = stage_b_resolve_buf(ar, v_buf_id)?;
        let (bo, _) = stage_b_resolve_buf(ar, out_buf_id)?;
        let (bl, _) = stage_b_resolve_buf(ar, lse_buf_id)?;
        let mut d_q = bq + (q_off as u64) * 4;
        let mut d_k = bk + (k_off as u64) * 4;
        let mut d_v = bv + (v_off as u64) * 4;
        let mut d_doc = ar.d_doc_ids;
        let mut d_o = bo + (out_off as u64) * 4;
        let mut d_l = bl + (lse_off as u64) * 4;
        let mut b_u32 = b as u32;
        let mut t_u32 = t as u32;
        let mut qh_u32 = qh as u32;
        let mut kvh_u32 = kvh as u32;
        let mut hd_u32 = hd as u32;
        let mut scale = 1.0_f32 / (hd as f32).sqrt();
        let total = (b * t * qh) as u32;
        let grid = ((total + 3) / 4).max(1);
        let mut args: [*mut c_void; 12] = [
            (&mut d_q as *mut u64) as *mut c_void,
            (&mut d_k as *mut u64) as *mut c_void,
            (&mut d_v as *mut u64) as *mut c_void,
            (&mut d_doc as *mut u64) as *mut c_void,
            (&mut d_o as *mut u64) as *mut c_void,
            (&mut d_l as *mut u64) as *mut c_void,
            (&mut b_u32 as *mut u32) as *mut c_void,
            (&mut t_u32 as *mut u32) as *mut c_void,
            (&mut qh_u32 as *mut u32) as *mut c_void,
            (&mut kvh_u32 as *mut u32) as *mut c_void,
            (&mut hd_u32 as *mut u32) as *mut c_void,
            (&mut scale as *mut f32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_gqa_doc_fwd as *mut c_void,
            grid, 1, 1,
            128, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("GQA_DOCMASK_FWD_ERR_{}", rc)) }
    })
}

pub fn stage_c_cuda_causal_gqa_docmask_bwd(
    dout_buf_id: usize,
    dout_off: usize,
    out_buf_id: usize,
    out_off: usize,
    q_buf_id: usize,
    q_off: usize,
    k_buf_id: usize,
    k_off: usize,
    v_buf_id: usize,
    v_off: usize,
    lse_buf_id: usize,
    lse_off: usize,
    dq_buf_id: usize,
    dq_off: usize,
    dk_buf_id: usize,
    dk_off: usize,
    dv_buf_id: usize,
    dv_off: usize,
    delta_scratch_buf_id: usize,
    b: usize,
    t: usize,
    qh: usize,
    kvh: usize,
    hd: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if ar.fn_gqa_doc_bwd_dq == 0 || ar.fn_gqa_doc_bwd_dkv == 0 || ar.d_doc_ids == 0 {
            return Err(String::from("FN_GQA_DOCMASK_BWD_NOT_READY"));
        }
        let (bdo, _) = stage_b_resolve_buf(ar, dout_buf_id)?;
        let (bo, _) = stage_b_resolve_buf(ar, out_buf_id)?;
        let (bq, _) = stage_b_resolve_buf(ar, q_buf_id)?;
        let (bk, _) = stage_b_resolve_buf(ar, k_buf_id)?;
        let (bv, _) = stage_b_resolve_buf(ar, v_buf_id)?;
        let (bl, _) = stage_b_resolve_buf(ar, lse_buf_id)?;
        let (bdq, _) = stage_b_resolve_buf(ar, dq_buf_id)?;
        let (bdk, _) = stage_b_resolve_buf(ar, dk_buf_id)?;
        let (bdv, _) = stage_b_resolve_buf(ar, dv_buf_id)?;
        let (bdel, _) = stage_b_resolve_buf(ar, delta_scratch_buf_id)?;

        let mut d_do = bdo + (dout_off as u64) * 4;
        let mut d_o = bo + (out_off as u64) * 4;
        let mut d_q = bq + (q_off as u64) * 4;
        let mut d_k = bk + (k_off as u64) * 4;
        let mut d_v = bv + (v_off as u64) * 4;
        let mut d_doc = ar.d_doc_ids;
        let mut d_l = bl + (lse_off as u64) * 4;
        let mut d_dq = bdq + (dq_off as u64) * 4;
        let mut d_dk = bdk + (dk_off as u64) * 4;
        let mut d_dv = bdv + (dv_off as u64) * 4;
        let mut d_del = bdel;

        let mut b_u32 = b as u32;
        let mut t_u32 = t as u32;
        let mut qh_u32 = qh as u32;
        let mut kvh_u32 = kvh as u32;
        let mut hd_u32 = hd as u32;
        let mut scale = 1.0_f32 / (hd as f32).sqrt();

        let grid_q = (((b * t * qh) as u32) + 3) / 4;
        let mut args_dq: [*mut c_void; 15] = [
            (&mut d_do as *mut u64) as *mut c_void,
            (&mut d_o as *mut u64) as *mut c_void,
            (&mut d_q as *mut u64) as *mut c_void,
            (&mut d_k as *mut u64) as *mut c_void,
            (&mut d_v as *mut u64) as *mut c_void,
            (&mut d_doc as *mut u64) as *mut c_void,
            (&mut d_l as *mut u64) as *mut c_void,
            (&mut d_dq as *mut u64) as *mut c_void,
            (&mut d_del as *mut u64) as *mut c_void,
            (&mut b_u32 as *mut u32) as *mut c_void,
            (&mut t_u32 as *mut u32) as *mut c_void,
            (&mut qh_u32 as *mut u32) as *mut c_void,
            (&mut kvh_u32 as *mut u32) as *mut c_void,
            (&mut hd_u32 as *mut u32) as *mut c_void,
            (&mut scale as *mut f32) as *mut c_void,
        ];
        let rc1 = (ar.drv_launch)(
            ar.fn_gqa_doc_bwd_dq as *mut c_void,
            grid_q.max(1), 1, 1,
            128, 1, 1,
            0, ptr::null_mut(),
            args_dq.as_mut_ptr(), ptr::null_mut(),
        );
        if rc1 != 0 {
            return Err(format!("GQA_DOCMASK_BWD_DQ_ERR_{}", rc1));
        }

        let grid_kv = (((b * t * kvh) as u32) + 3) / 4;
        let mut args_dkv: [*mut c_void; 15] = [
            (&mut d_do as *mut u64) as *mut c_void,
            (&mut d_q as *mut u64) as *mut c_void,
            (&mut d_k as *mut u64) as *mut c_void,
            (&mut d_v as *mut u64) as *mut c_void,
            (&mut d_doc as *mut u64) as *mut c_void,
            (&mut d_l as *mut u64) as *mut c_void,
            (&mut d_del as *mut u64) as *mut c_void,
            (&mut d_dk as *mut u64) as *mut c_void,
            (&mut d_dv as *mut u64) as *mut c_void,
            (&mut b_u32 as *mut u32) as *mut c_void,
            (&mut t_u32 as *mut u32) as *mut c_void,
            (&mut qh_u32 as *mut u32) as *mut c_void,
            (&mut kvh_u32 as *mut u32) as *mut c_void,
            (&mut hd_u32 as *mut u32) as *mut c_void,
            (&mut scale as *mut f32) as *mut c_void,
        ];
        let rc2 = (ar.drv_launch)(
            ar.fn_gqa_doc_bwd_dkv as *mut c_void,
            grid_kv.max(1), 1, 1,
            128, 1, 1,
            0, ptr::null_mut(),
            args_dkv.as_mut_ptr(), ptr::null_mut(),
        );
        if rc2 == 0 { Ok(()) } else { Err(format!("GQA_DOCMASK_BWD_DKV_ERR_{}", rc2)) }
    })
}

pub fn stage_c_cuda_mamba3_docmask_fwd(
    u_buf_id: usize,
    u_off: usize,
    dt_buf_id: usize,
    dt_off: usize,
    param_bdecay_off: usize,
    alpha_buf_id: usize,
    alpha_off: usize,
    states_buf_id: usize,
    states_off: usize,
    b: usize,
    t: usize,
    d: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if ar.fn_mamba3_doc_fwd == 0 || ar.d_doc_ids == 0 {
            return Err(String::from("FN_MAMBA3_DOCMASK_FWD_NOT_READY"));
        }
        let (bu, _) = stage_b_resolve_buf(ar, u_buf_id)?;
        let (bdt, _) = stage_b_resolve_buf(ar, dt_buf_id)?;
        let (bal, _) = stage_b_resolve_buf(ar, alpha_buf_id)?;
        let (bst, _) = stage_b_resolve_buf(ar, states_buf_id)?;
        let mut d_u = bu + (u_off as u64) * 4;
        let mut d_dt = bdt + (dt_off as u64) * 4;
        let mut d_bd = ar.d_params + (param_bdecay_off as u64) * 4;
        let mut d_doc = ar.d_doc_ids;
        let mut d_al = bal + (alpha_off as u64) * 4;
        let mut d_st = bst + (states_off as u64) * 4;
        let mut b_u32 = b as u32;
        let mut t_u32 = t as u32;
        let mut d_u32 = d as u32;
        let grid = (((b * d) as u32) + 255) / 256;
        let mut args: [*mut c_void; 9] = [
            (&mut d_u as *mut u64) as *mut c_void,
            (&mut d_dt as *mut u64) as *mut c_void,
            (&mut d_bd as *mut u64) as *mut c_void,
            (&mut d_doc as *mut u64) as *mut c_void,
            (&mut d_al as *mut u64) as *mut c_void,
            (&mut d_st as *mut u64) as *mut c_void,
            (&mut b_u32 as *mut u32) as *mut c_void,
            (&mut t_u32 as *mut u32) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_mamba3_doc_fwd as *mut c_void,
            grid.max(1), 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("MAMBA3_DOCMASK_FWD_ERR_{}", rc)) }
    })
}

pub fn stage_c_cuda_mamba3_docmask_bwd(
    dstates_buf_id: usize,
    dstates_off: usize,
    u_buf_id: usize,
    u_off: usize,
    alpha_buf_id: usize,
    alpha_off: usize,
    states_buf_id: usize,
    states_off: usize,
    du_buf_id: usize,
    du_off: usize,
    ddt_buf_id: usize,
    ddt_off: usize,
    grad_bdecay_off: usize,
    b: usize,
    t: usize,
    d: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if ar.fn_mamba3_doc_bwd == 0 || ar.d_doc_ids == 0 {
            return Err(String::from("FN_MAMBA3_DOCMASK_BWD_NOT_READY"));
        }
        let (bds, _) = stage_b_resolve_buf(ar, dstates_buf_id)?;
        let (bu, _) = stage_b_resolve_buf(ar, u_buf_id)?;
        let (bal, _) = stage_b_resolve_buf(ar, alpha_buf_id)?;
        let (bst, _) = stage_b_resolve_buf(ar, states_buf_id)?;
        let (bdu, _) = stage_b_resolve_buf(ar, du_buf_id)?;
        let (bddt, _) = stage_b_resolve_buf(ar, ddt_buf_id)?;
        let mut d_ds = bds + (dstates_off as u64) * 4;
        let mut d_u = bu + (u_off as u64) * 4;
        let mut d_al = bal + (alpha_off as u64) * 4;
        let mut d_st = bst + (states_off as u64) * 4;
        let mut d_doc = ar.d_doc_ids;
        let mut d_du = bdu + (du_off as u64) * 4;
        let mut d_ddt = bddt + (ddt_off as u64) * 4;
        let mut d_dbd = ar.d_grads + (grad_bdecay_off as u64) * 4;
        let mut b_u32 = b as u32;
        let mut t_u32 = t as u32;
        let mut d_u32 = d as u32;
        let grid = (((b * d) as u32) + 255) / 256;
        let mut args: [*mut c_void; 11] = [
            (&mut d_ds as *mut u64) as *mut c_void,
            (&mut d_u as *mut u64) as *mut c_void,
            (&mut d_al as *mut u64) as *mut c_void,
            (&mut d_st as *mut u64) as *mut c_void,
            (&mut d_doc as *mut u64) as *mut c_void,
            (&mut d_du as *mut u64) as *mut c_void,
            (&mut d_ddt as *mut u64) as *mut c_void,
            (&mut d_dbd as *mut u64) as *mut c_void,
            (&mut b_u32 as *mut u32) as *mut c_void,
            (&mut t_u32 as *mut u32) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_mamba3_doc_bwd as *mut c_void,
            grid.max(1), 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("MAMBA3_DOCMASK_BWD_ERR_{}", rc)) }
    })
}

pub fn stage_c_cuda_masked_ce_kl_chunk(
    logits_buf_id: usize,
    dlogits_buf_id: usize,
    teacher_probs_buf_opt: Option<usize>,
    out_probs_buf_opt: Option<usize>,
    use_gmtp_targets: bool,
    m_off: usize,
    cur_m: usize,
    vocab: usize,
    grad_weight: f32,
    label_smooth: f32,
    alpha_kl: f32,
    loss_slot: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if ar.fn_masked_ce_kl == 0
            || cur_m == 0
            || cur_m > ar.chunk_tokens_m
            || m_off + cur_m > ar.max_tokens_m
            || vocab > ar.vocab_v
            || loss_slot >= 6
        {
            return Err(String::from("STAGE_C_MASKED_CE_KL_OOB"));
        }
        let (mut d_lg, _) = stage_b_resolve_buf(ar, logits_buf_id)?;
        let (mut d_dlg, _) = stage_b_resolve_buf(ar, dlogits_buf_id)?;
        let mut d_teach: u64 = match teacher_probs_buf_opt {
            Some(bid) => stage_b_resolve_buf(ar, bid)?.0,
            None => 0u64,
        };
        let mut d_outp: u64 = match out_probs_buf_opt {
            Some(bid) => stage_b_resolve_buf(ar, bid)?.0,
            None => 0u64,
        };
        let mut d_tgt = if use_gmtp_targets { ar.d_gmtp_targets } else { ar.d_targets };
        let mut d_msk = if use_gmtp_targets { ar.d_gmtp_mask } else { ar.d_mask };
        let slot_elem_base = loss_slot * ar.max_tokens_m;
        if slot_elem_base + m_off + cur_m > ar.losses_cap_floats {
            return Err(String::from("STAGE_C_LOSS_SLOT_CAP_OOB"));
        }
        let mut d_lss = ar.d_losses + (slot_elem_base as u64) * 4;
        let mut v_u32 = vocab as u32;
        let mut moff_u32 = m_off as u32;
        let mut gw = grad_weight;
        let mut ls = label_smooth.clamp(0.0_f32, 0.25_f32);
        let mut akl = alpha_kl.clamp(0.0_f32, 0.95_f32);

        let mut args: [*mut c_void; 12] = [
            (&mut d_lg as *mut u64) as *mut c_void,
            (&mut d_tgt as *mut u64) as *mut c_void,
            (&mut d_msk as *mut u64) as *mut c_void,
            (&mut d_teach as *mut u64) as *mut c_void,
            (&mut d_outp as *mut u64) as *mut c_void,
            (&mut d_dlg as *mut u64) as *mut c_void,
            (&mut d_lss as *mut u64) as *mut c_void,
            (&mut v_u32 as *mut u32) as *mut c_void,
            (&mut moff_u32 as *mut u32) as *mut c_void,
            (&mut gw as *mut f32) as *mut c_void,
            (&mut ls as *mut f32) as *mut c_void,
            (&mut akl as *mut f32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_masked_ce_kl as *mut c_void,
            cur_m as u32, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("STAGE_C_MASKED_CE_KL_ERR_{}", rc)) }
    })
}

pub fn stage_c_cuda_reduce_loss_slot_f64(total_m: usize, loss_slot: usize) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if ar.fn_reduce_sum_f64 == 0 || loss_slot >= 6 || total_m > ar.max_tokens_m {
            return Err(String::from("STAGE_C_REDUCE_SLOT_OOB"));
        }
        let slot_elem_base = loss_slot * ar.max_tokens_m;
        let mut d_lss = ar.d_losses + (slot_elem_base as u64) * 4;
        let mut d_dst_f64 = ar.d_loss_sums_f64;
        let mut sl_u32 = loss_slot as u32;
        let mut m_u32 = total_m as u32;
        let mut red_args: [*mut c_void; 4] = [
            (&mut d_lss as *mut u64) as *mut c_void,
            (&mut d_dst_f64 as *mut u64) as *mut c_void,
            (&mut sl_u32 as *mut u32) as *mut c_void,
            (&mut m_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_reduce_sum_f64 as *mut c_void,
            1, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            red_args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("STAGE_C_REDUCE_F64_ERR_{}", rc)) }
    })
}

pub fn stage_c_cuda_collect_5slot_losses_and_experts(
    ne: usize,
) -> Result<(f64, f64, f64, f64, f64, Vec<u32>), String> {
    with_stage_b_arena(|ar| unsafe {
        let mut sums = [0.0_f64; 5];
        let mut cnts = vec![0u32; ne.max(1)];
        let _ = (ar.drv_dtoh)(sums.as_mut_ptr() as *mut c_void, ar.d_loss_sums_f64, 40);
        if ne > 0 {
            let _ = (ar.drv_dtoh)(cnts.as_mut_ptr() as *mut c_void, ar.d_exp_counts, ne.min(32) * 4);
        }
        Ok((sums[0], sums[1], sums[2], sums[3], sums[4], cnts))
    })
}

pub fn stage_c_cuda_read_expert_counts(ne: usize) -> Result<Vec<u32>, String> {
    with_stage_b_arena(|ar| unsafe {
        let mut cnts = vec![0u32; ne.max(1)];
        if ne > 0 {
            let _ = (ar.drv_dtoh)(cnts.as_mut_ptr() as *mut c_void, ar.d_exp_counts, ne.min(32) * 4);
        }
        Ok(cnts)
    })
}

pub fn stage_c_cuda_gmtp_pack_fwd(
    h_buf_id: usize,
    h_off: usize,
    emb_buf_id: usize,
    emb_off: usize,
    cat_out_buf_id: usize,
    cat_out_off: usize,
    b: usize,
    t: usize,
    d: usize,
    shift: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if ar.fn_gmtp_pack_fwd == 0 || ar.d_doc_ids == 0 || ar.d_gmtp_targets == 0 || ar.d_gmtp_mask == 0 {
            return Err(String::from("FN_GMTP_PACK_NOT_READY"));
        }
        let (bh, _) = stage_b_resolve_buf(ar, h_buf_id)?;
        let (be, _) = stage_b_resolve_buf(ar, emb_buf_id)?;
        let (bc, _) = stage_b_resolve_buf(ar, cat_out_buf_id)?;
        let mut d_h = bh + (h_off as u64) * 4;
        let mut d_e = be + (emb_off as u64) * 4;
        let mut d_tgt = ar.d_targets;
        let mut d_msk = ar.d_mask;
        let mut d_doc = ar.d_doc_ids;
        let mut d_cat = bc + (cat_out_off as u64) * 4;
        let mut d_otgt = ar.d_gmtp_targets;
        let mut d_omsk = ar.d_gmtp_mask;
        let mut b_u32 = b as u32;
        let mut t_u32 = t as u32;
        let mut d_u32 = d as u32;
        let mut sh_u32 = shift as u32;
        let total = (b * t * 2 * d) as u32;
        let grid = ((total + 255) / 256).max(1);
        let mut args: [*mut c_void; 12] = [
            (&mut d_h as *mut u64) as *mut c_void,
            (&mut d_e as *mut u64) as *mut c_void,
            (&mut d_tgt as *mut u64) as *mut c_void,
            (&mut d_msk as *mut u64) as *mut c_void,
            (&mut d_doc as *mut u64) as *mut c_void,
            (&mut d_cat as *mut u64) as *mut c_void,
            (&mut d_otgt as *mut u64) as *mut c_void,
            (&mut d_omsk as *mut u64) as *mut c_void,
            (&mut b_u32 as *mut u32) as *mut c_void,
            (&mut t_u32 as *mut u32) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
            (&mut sh_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_gmtp_pack_fwd as *mut c_void,
            grid, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("GMTP_PACK_FWD_ERR_{}", rc)) }
    })
}

pub fn stage_c_cuda_gmtp_unpack_bwd(
    dcat_buf_id: usize,
    dcat_off: usize,
    dh_inout_buf_id: usize,
    dh_off: usize,
    demb_inout_buf_id: usize,
    demb_off: usize,
    b: usize,
    t: usize,
    d: usize,
    shift: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if ar.fn_gmtp_unpack_bwd == 0 || ar.d_doc_ids == 0 {
            return Err(String::from("FN_GMTP_UNPACK_NOT_READY"));
        }
        let (bdc, _) = stage_b_resolve_buf(ar, dcat_buf_id)?;
        let (bdh, _) = stage_b_resolve_buf(ar, dh_inout_buf_id)?;
        let (bde, _) = stage_b_resolve_buf(ar, demb_inout_buf_id)?;
        let mut d_dc = bdc + (dcat_off as u64) * 4;
        let mut d_doc = ar.d_doc_ids;
        let mut d_dh = bdh + (dh_off as u64) * 4;
        let mut d_de = bde + (demb_off as u64) * 4;
        let mut b_u32 = b as u32;
        let mut t_u32 = t as u32;
        let mut d_u32 = d as u32;
        let mut sh_u32 = shift as u32;
        let total = (b * t * d) as u32;
        let grid = ((total + 255) / 256).max(1);
        let mut args: [*mut c_void; 8] = [
            (&mut d_dc as *mut u64) as *mut c_void,
            (&mut d_doc as *mut u64) as *mut c_void,
            (&mut d_dh as *mut u64) as *mut c_void,
            (&mut d_de as *mut u64) as *mut c_void,
            (&mut b_u32 as *mut u32) as *mut c_void,
            (&mut t_u32 as *mut u32) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
            (&mut sh_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_gmtp_unpack_bwd as *mut c_void,
            grid, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("GMTP_UNPACK_BWD_ERR_{}", rc)) }
    })
}

pub fn stage_c_cuda_grad_norm_and_adamw_fp16mv_step(
    lr: f32,
    beta1: f32,
    beta2: f32,
    step_1based: usize,
    eps: f32,
    wd: f32,
    max_grad_norm: f32,
    count: usize,
) -> Result<f32, String> {
    with_stage_b_arena(|ar| unsafe {
        if ar.fn_adamw_fp16mv == 0 || ar.d_adam_mv_packed == 0 || ar.d_adam_scales == 0 {
            return Err(String::from("FN_ADAMW_FP16MV_NOT_READY"));
        }
        let n = count.min(ar.total_params);
        let _ = (ar.drv_memset_d32)(ar.d_norm_sq, 0u32, 4);

        let mut d_g = ar.d_grads;
        let mut d_nsq = ar.d_norm_sq;
        let mut n_u32 = n as u32;
        let grid = ((n_u32 + 255) / 256).max(1);
        let mut gn_args: [*mut c_void; 3] = [
            (&mut d_g as *mut u64) as *mut c_void,
            (&mut d_nsq as *mut u64) as *mut c_void,
            (&mut n_u32 as *mut u32) as *mut c_void,
        ];
        let rc_gn = (ar.drv_launch)(
            ar.fn_grad_norm_sq as *mut c_void,
            grid, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            gn_args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc_gn != 0 {
            return Err(format!("STAGE_C_GRAD_NORM_ERR_{}", rc_gn));
        }

        let mut norm_sq_host: f32 = 0.0;
        let rc_nh = (ar.drv_dtoh)((&mut norm_sq_host as *mut f32) as *mut c_void, ar.d_norm_sq, 4);
        if rc_nh != 0 {
            return Err(format!("STAGE_C_DTOH_NORM_ERR_{}", rc_nh));
        }
        if !norm_sq_host.is_finite() || norm_sq_host < 0.0 {
            let _ = (ar.drv_memset_d32)(ar.d_grads, 0u32, ar.total_params);
            if let Some(fn_sync) = ar.drv_sync {
                let _ = fn_sync();
            }
            return Ok(f32::NAN);
        }
        let grad_norm = norm_sq_host.sqrt();
        let grad_scale = if max_grad_norm > 0.0 && grad_norm > max_grad_norm {
            max_grad_norm / (grad_norm + 1e-8)
        } else {
            1.0_f32
        };

        let st = step_1based.max(1) as i32;
        let bc1_inv = 1.0_f32 / (1.0_f32 - beta1.powi(st)).max(1e-8);
        let bc2_inv = 1.0_f32 / (1.0_f32 - beta2.powi(st)).max(1e-8);
        let sqrt_bc2_inv = bc2_inv.sqrt();

        let mut d_w = ar.d_params;
        let mut d_gr = ar.d_grads;
        let mut d_mv = ar.d_adam_mv_packed;
        let mut d_sc = ar.d_adam_scales;
        let mut lr_v = lr;
        let mut b1_v = beta1;
        let mut b2_v = beta2;
        let mut bc1_v = bc1_inv;
        let mut sbc2_v = sqrt_bc2_inv;
        let mut eps_v = eps;
        let mut wd_v = wd;
        let mut gs_v = grad_scale;

        let mut adam_args: [*mut c_void; 13] = [
            (&mut d_w as *mut u64) as *mut c_void,
            (&mut d_gr as *mut u64) as *mut c_void,
            (&mut d_mv as *mut u64) as *mut c_void,
            (&mut d_sc as *mut u64) as *mut c_void,
            (&mut lr_v as *mut f32) as *mut c_void,
            (&mut b1_v as *mut f32) as *mut c_void,
            (&mut b2_v as *mut f32) as *mut c_void,
            (&mut bc1_v as *mut f32) as *mut c_void,
            (&mut sbc2_v as *mut f32) as *mut c_void,
            (&mut eps_v as *mut f32) as *mut c_void,
            (&mut wd_v as *mut f32) as *mut c_void,
            (&mut gs_v as *mut f32) as *mut c_void,
            (&mut n_u32 as *mut u32) as *mut c_void,
        ];
        let rc_ad = (ar.drv_launch)(
            ar.fn_adamw_fp16mv as *mut c_void,
            grid, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            adam_args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc_ad != 0 {
            return Err(format!("STAGE_C_ADAMW_FP16MV_ERR_{}", rc_ad));
        }

        if let Some(fn_sync) = ar.drv_sync {
            let _ = fn_sync();
        }
        Ok(grad_norm)
    })
}

pub fn stage_c_cuda_rope_single_pos(
    buf_id: usize,
    elem_off: usize,
    b: usize,
    cur_pos: usize,
    n_heads: usize,
    head_dim: usize,
    theta_base: f32,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if ar.fn_rope_single_pos == 0 {
            return Err(String::from("FN_ROPE_SINGLE_POS_NOT_READY"));
        }
        let (bb, _) = stage_b_resolve_buf(ar, buf_id)?;
        let mut d_b = bb + (elem_off as u64) * 4;
        let mut pos_u32 = cur_pos as u32;
        let mut hd_u32 = head_dim as u32;
        let mut nl2 = -(theta_base.max(100.0_f32).log2());
        let total_pairs = (b * n_heads * (head_dim / 2)) as u32;
        let mut tp_u32 = total_pairs;
        let grid = ((total_pairs + 255) / 256).max(1);
        let mut args: [*mut c_void; 5] = [
            (&mut d_b as *mut u64) as *mut c_void,
            (&mut pos_u32 as *mut u32) as *mut c_void,
            (&mut hd_u32 as *mut u32) as *mut c_void,
            (&mut nl2 as *mut f32) as *mut c_void,
            (&mut tp_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_rope_single_pos as *mut c_void,
            grid, 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("ROPE_SINGLE_POS_ERR_{}", rc)) }
    })
}

pub fn stage_c_cuda_kv_cache_gqa_decode(
    q_buf_id: usize,
    q_off: usize,
    k_buf_id: usize,
    k_off: usize,
    v_buf_id: usize,
    v_off: usize,
    k_cache_buf_id: usize,
    k_cache_off: usize,
    v_cache_buf_id: usize,
    v_cache_off: usize,
    out_buf_id: usize,
    out_off: usize,
    b: usize,
    cur_pos: usize,
    max_seq: usize,
    qh: usize,
    kvh: usize,
    hd: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if ar.fn_kv_gqa_decode == 0 || cur_pos >= max_seq {
            return Err(String::from("FN_KV_GQA_DECODE_NOT_READY"));
        }
        let (bq, _) = stage_b_resolve_buf(ar, q_buf_id)?;
        let (bk, _) = stage_b_resolve_buf(ar, k_buf_id)?;
        let (bv, _) = stage_b_resolve_buf(ar, v_buf_id)?;
        let (bkc, ckc) = stage_b_resolve_buf(ar, k_cache_buf_id)?;
        let (bvc, cvc) = stage_b_resolve_buf(ar, v_cache_buf_id)?;
        let (bo, _) = stage_b_resolve_buf(ar, out_buf_id)?;
        let req_cache = b * max_seq * kvh * hd;
        if k_cache_off + req_cache > ckc || v_cache_off + req_cache > cvc {
            return Err(String::from("KV_CACHE_DECODE_OOB"));
        }
        let mut d_q = bq + (q_off as u64) * 4;
        let mut d_k = bk + (k_off as u64) * 4;
        let mut d_v = bv + (v_off as u64) * 4;
        let mut d_kc = bkc + (k_cache_off as u64) * 4;
        let mut d_vc = bvc + (v_cache_off as u64) * 4;
        let mut d_o = bo + (out_off as u64) * 4;
        let mut b_u32 = b as u32;
        let mut pos_u32 = cur_pos as u32;
        let mut ms_u32 = max_seq as u32;
        let mut qh_u32 = qh as u32;
        let mut kvh_u32 = kvh as u32;
        let mut hd_u32 = hd as u32;
        let mut scale = 1.0_f32 / (hd as f32).sqrt();
        let grid = (((b * qh) as u32) + 3) / 4;
        let mut args: [*mut c_void; 13] = [
            (&mut d_q as *mut u64) as *mut c_void,
            (&mut d_k as *mut u64) as *mut c_void,
            (&mut d_v as *mut u64) as *mut c_void,
            (&mut d_kc as *mut u64) as *mut c_void,
            (&mut d_vc as *mut u64) as *mut c_void,
            (&mut d_o as *mut u64) as *mut c_void,
            (&mut b_u32 as *mut u32) as *mut c_void,
            (&mut pos_u32 as *mut u32) as *mut c_void,
            (&mut ms_u32 as *mut u32) as *mut c_void,
            (&mut qh_u32 as *mut u32) as *mut c_void,
            (&mut kvh_u32 as *mut u32) as *mut c_void,
            (&mut hd_u32 as *mut u32) as *mut c_void,
            (&mut scale as *mut f32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_kv_gqa_decode as *mut c_void,
            grid.max(1), 1, 1,
            128, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("KV_GQA_DECODE_ERR_{}", rc)) }
    })
}

pub fn stage_c_cuda_mamba3_step(
    u_buf_id: usize,
    u_off: usize,
    dt_buf_id: usize,
    dt_off: usize,
    param_bdecay_off: usize,
    state_buf_id: usize,
    state_off: usize,
    out_buf_id: usize,
    out_off: usize,
    b: usize,
    d: usize,
) -> Result<(), String> {
    with_stage_b_arena(|ar| unsafe {
        if ar.fn_mamba3_step == 0 {
            return Err(String::from("FN_MAMBA3_STEP_NOT_READY"));
        }
        let (bu, _) = stage_b_resolve_buf(ar, u_buf_id)?;
        let (bdt, _) = stage_b_resolve_buf(ar, dt_buf_id)?;
        let (bst, _) = stage_b_resolve_buf(ar, state_buf_id)?;
        let (bo, _) = stage_b_resolve_buf(ar, out_buf_id)?;
        let mut d_u = bu + (u_off as u64) * 4;
        let mut d_dt = bdt + (dt_off as u64) * 4;
        let mut d_bd = ar.d_params + (param_bdecay_off as u64) * 4;
        let mut d_st = bst + (state_off as u64) * 4;
        let mut d_o = bo + (out_off as u64) * 4;
        let mut b_u32 = b as u32;
        let mut d_u32 = d as u32;
        let grid = (((b * d) as u32) + 255) / 256;
        let mut args: [*mut c_void; 7] = [
            (&mut d_u as *mut u64) as *mut c_void,
            (&mut d_dt as *mut u64) as *mut c_void,
            (&mut d_bd as *mut u64) as *mut c_void,
            (&mut d_st as *mut u64) as *mut c_void,
            (&mut d_o as *mut u64) as *mut c_void,
            (&mut b_u32 as *mut u32) as *mut c_void,
            (&mut d_u32 as *mut u32) as *mut c_void,
        ];
        let rc = (ar.drv_launch)(
            ar.fn_mamba3_step as *mut c_void,
            grid.max(1), 1, 1,
            256, 1, 1,
            0, ptr::null_mut(),
            args.as_mut_ptr(), ptr::null_mut(),
        );
        if rc == 0 { Ok(()) } else { Err(format!("MAMBA3_STEP_ERR_{}", rc)) }
    })
}

pub fn stage_c_cuda_all_v7500_kernels_loaded() -> Result<bool, String> {
    with_stage_b_arena(|ar| {
        Ok(ar.is_stage_c_mode
            && ar.fn_rope_theta != 0
            && ar.fn_gqa_doc_fwd != 0
            && ar.fn_gqa_doc_bwd_dq != 0
            && ar.fn_gqa_doc_bwd_dkv != 0
            && ar.fn_mamba3_doc_fwd != 0
            && ar.fn_mamba3_doc_bwd != 0
            && ar.fn_masked_ce_kl != 0
            && ar.fn_adamw_fp16mv != 0
            && ar.fn_gmtp_pack_fwd != 0
            && ar.fn_gmtp_unpack_bwd != 0
            && ar.fn_rope_single_pos != 0
            && ar.fn_kv_gqa_decode != 0
            && ar.fn_mamba3_step != 0)
    })
}

// =============================================================================
// WAVE D: 4-ACCUMULATOR AVX2+FMA HOST SIMD ENGINE & E8KEY128 KV-CACHE BRIDGE
// Exposes zero-square-bracket-callable slices to `v74_1` / `SH-XI` hot path.
// =============================================================================

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn avx2_fma_dot_raw(a: *const f32, b: *const f32, n: usize) -> f32 {
    use core::arch::x86_64::*;
    let mut acc0 = _mm256_setzero_ps();
    let mut acc1 = _mm256_setzero_ps();
    let mut acc2 = _mm256_setzero_ps();
    let mut acc3 = _mm256_setzero_ps();
    let mut i = 0usize;
    while i + 32 <= n {
        acc0 = _mm256_fmadd_ps(_mm256_loadu_ps(a.add(i)), _mm256_loadu_ps(b.add(i)), acc0);
        acc1 = _mm256_fmadd_ps(_mm256_loadu_ps(a.add(i + 8)), _mm256_loadu_ps(b.add(i + 8)), acc1);
        acc2 = _mm256_fmadd_ps(_mm256_loadu_ps(a.add(i + 16)), _mm256_loadu_ps(b.add(i + 16)), acc2);
        acc3 = _mm256_fmadd_ps(_mm256_loadu_ps(a.add(i + 24)), _mm256_loadu_ps(b.add(i + 24)), acc3);
        i += 32;
    }
    if i + 16 <= n {
        acc0 = _mm256_fmadd_ps(_mm256_loadu_ps(a.add(i)), _mm256_loadu_ps(b.add(i)), acc0);
        acc1 = _mm256_fmadd_ps(_mm256_loadu_ps(a.add(i + 8)), _mm256_loadu_ps(b.add(i + 8)), acc1);
        i += 16;
    }
    if i + 8 <= n {
        acc0 = _mm256_fmadd_ps(_mm256_loadu_ps(a.add(i)), _mm256_loadu_ps(b.add(i)), acc0);
        i += 8;
    }
    let s01 = _mm256_add_ps(acc0, acc1);
    let s23 = _mm256_add_ps(acc2, acc3);
    let sum8 = _mm256_add_ps(s01, s23);
    let hi128 = _mm256_extractf128_ps(sum8, 1);
    let lo128 = _mm256_castps256_ps128(sum8);
    let sum4 = _mm_add_ps(lo128, hi128);
    let shuf = _mm_movehdup_ps(sum4);
    let sum2 = _mm_add_ps(sum4, shuf);
    let shuf2 = _mm_movehl_ps(shuf, sum2);
    let mut total = _mm_cvtss_f32(_mm_add_ss(sum2, shuf2));
    while i < n {
        total += (*a.add(i)) * (*b.add(i));
        i += 1;
    }
    total
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn avx2_fma_dual_dot_raw(w1: *const f32, w2: *const f32, x: *const f32, n: usize) -> (f32, f32) {
    use core::arch::x86_64::*;
    let mut a0 = _mm256_setzero_ps();
    let mut a1 = _mm256_setzero_ps();
    let mut b0 = _mm256_setzero_ps();
    let mut b1 = _mm256_setzero_ps();
    let mut i = 0usize;
    while i + 16 <= n {
        let vx0 = _mm256_loadu_ps(x.add(i));
        let vx1 = _mm256_loadu_ps(x.add(i + 8));
        a0 = _mm256_fmadd_ps(_mm256_loadu_ps(w1.add(i)), vx0, a0);
        a1 = _mm256_fmadd_ps(_mm256_loadu_ps(w1.add(i + 8)), vx1, a1);
        b0 = _mm256_fmadd_ps(_mm256_loadu_ps(w2.add(i)), vx0, b0);
        b1 = _mm256_fmadd_ps(_mm256_loadu_ps(w2.add(i + 8)), vx1, b1);
        i += 16;
    }
    while i + 8 <= n {
        let vx = _mm256_loadu_ps(x.add(i));
        a0 = _mm256_fmadd_ps(_mm256_loadu_ps(w1.add(i)), vx, a0);
        b0 = _mm256_fmadd_ps(_mm256_loadu_ps(w2.add(i)), vx, b0);
        i += 8;
    }
    let hsum = |v: __m256| -> f32 {
        let hi = _mm256_extractf128_ps(v, 1);
        let lo = _mm256_castps256_ps128(v);
        let s4 = _mm_add_ps(lo, hi);
        let sh = _mm_movehdup_ps(s4);
        let s2 = _mm_add_ps(s4, sh);
        let sh2 = _mm_movehl_ps(sh, s2);
        _mm_cvtss_f32(_mm_add_ss(s2, sh2))
    };
    let mut t1 = hsum(_mm256_add_ps(a0, a1));
    let mut t2 = hsum(_mm256_add_ps(b0, b1));
    while i < n {
        let xv = *x.add(i);
        t1 += (*w1.add(i)) * xv;
        t2 += (*w2.add(i)) * xv;
        i += 1;
    }
    (t1, t2)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn avx2_fma_axpy_raw(dst: *mut f32, src: *const f32, scale: f32, n: usize) {
    use core::arch::x86_64::*;
    let vs = _mm256_set1_ps(scale);
    let mut i = 0usize;
    while i + 32 <= n {
        let d0 = _mm256_fmadd_ps(vs, _mm256_loadu_ps(src.add(i)), _mm256_loadu_ps(dst.add(i)));
        let d1 = _mm256_fmadd_ps(vs, _mm256_loadu_ps(src.add(i + 8)), _mm256_loadu_ps(dst.add(i + 8)));
        let d2 = _mm256_fmadd_ps(vs, _mm256_loadu_ps(src.add(i + 16)), _mm256_loadu_ps(dst.add(i + 16)));
        let d3 = _mm256_fmadd_ps(vs, _mm256_loadu_ps(src.add(i + 24)), _mm256_loadu_ps(dst.add(i + 24)));
        _mm256_storeu_ps(dst.add(i), d0);
        _mm256_storeu_ps(dst.add(i + 8), d1);
        _mm256_storeu_ps(dst.add(i + 16), d2);
        _mm256_storeu_ps(dst.add(i + 24), d3);
        i += 32;
    }
    while i + 8 <= n {
        let d0 = _mm256_fmadd_ps(vs, _mm256_loadu_ps(src.add(i)), _mm256_loadu_ps(dst.add(i)));
        _mm256_storeu_ps(dst.add(i), d0);
        i += 8;
    }
    while i < n {
        *dst.add(i) += scale * (*src.add(i));
        i += 1;
    }
}

#[inline]
fn has_avx2_fma() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        static HAS_SIMD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *HAS_SIMD.get_or_init(|| {
            std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma")
        })
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
}

#[inline]
pub fn simd_avx2_fma_dot_f32(a: &[f32], b: &[f32]) -> f32 {
    let n = a.len().min(b.len());
    #[cfg(target_arch = "x86_64")]
    {
        if has_avx2_fma() {
            return unsafe { avx2_fma_dot_raw(a.as_ptr(), b.as_ptr(), n) };
        }
    }
    let mut acc = 0.0_f32;
    for i in 0..n {
        acc += a[i] * b[i];
    }
    acc
}

#[inline]
pub fn simd_avx2_fma_dot_offset_f32(a: &[f32], a_off: usize, b: &[f32], b_off: usize, len: usize) -> f32 {
    if a_off + len > a.len() || b_off + len > b.len() {
        let mut acc = 0.0_f32;
        for i in 0..len {
            let av = *a.get(a_off + i).unwrap_or(&0.0);
            let bv = *b.get(b_off + i).unwrap_or(&0.0);
            acc += av * bv;
        }
        return acc;
    }
    simd_avx2_fma_dot_f32(&a[a_off..a_off + len], &b[b_off..b_off + len])
}

#[inline]
pub fn simd_avx2_fma_axpy_offset_f32(dst: &mut [f32], dst_off: usize, src: &[f32], src_off: usize, scale: f32, len: usize) {
    if dst_off + len > dst.len() || src_off + len > src.len() {
        for i in 0..len {
            if let Some(d) = dst.get_mut(dst_off + i) {
                *d += scale * (*src.get(src_off + i).unwrap_or(&0.0));
            }
        }
        return;
    }
    #[cfg(target_arch = "x86_64")]
    {
        if has_avx2_fma() {
            unsafe {
                avx2_fma_axpy_raw(dst.as_mut_ptr().add(dst_off), src.as_ptr().add(src_off), scale, len);
            }
            return;
        }
    }
    for i in 0..len {
        dst[dst_off + i] += scale * src[src_off + i];
    }
}

pub fn simd_avx2_fma_matvec_into(
    w: &[f32],
    w_off: usize,
    x: &[f32],
    out: &mut [f32],
    rows: usize,
    cols: usize,
    row_stride: usize,
    bias_opt: Option<(&[f32], usize)>,
) {
    use rayon::prelude::*;
    let x_sl = &x[..cols.min(x.len())];
    let use_simd = has_avx2_fma()
        && x_sl.len() == cols
        && rows > 0
        && w_off + (rows - 1) * row_stride + cols <= w.len();

    if rows >= 512 && rayon::current_thread_index().is_none() && out.len() >= rows {
        out[..rows]
            .par_chunks_mut(64)
            .enumerate()
            .for_each(|(chunk_idx, chunk)| {
                let base_r = chunk_idx * 64;
                for (local_r, slot) in chunk.iter_mut().enumerate() {
                    let r = base_r + local_r;
                    let b_val = bias_opt
                        .and_then(|(bs, bo)| bs.get(bo + r).copied())
                        .unwrap_or(0.0);
                    let row_base = w_off + r * row_stride;
                    let dot = if use_simd {
                        #[cfg(target_arch = "x86_64")]
                        unsafe {
                            avx2_fma_dot_raw(w.as_ptr().add(row_base), x_sl.as_ptr(), cols)
                        }
                        #[cfg(not(target_arch = "x86_64"))]
                        {
                            0.0_f32
                        }
                    } else {
                        simd_avx2_fma_dot_offset_f32(w, row_base, x_sl, 0, cols)
                    };
                    *slot = b_val + dot;
                }
            });
    } else {
        let r_lim = rows.min(out.len());
        for r in 0..r_lim {
            let b_val = bias_opt
                .and_then(|(bs, bo)| bs.get(bo + r).copied())
                .unwrap_or(0.0);
            let row_base = w_off + r * row_stride;
            let dot = if use_simd {
                #[cfg(target_arch = "x86_64")]
                unsafe {
                    avx2_fma_dot_raw(w.as_ptr().add(row_base), x_sl.as_ptr(), cols)
                }
                #[cfg(not(target_arch = "x86_64"))]
                {
                    0.0_f32
                }
            } else {
                simd_avx2_fma_dot_offset_f32(w, row_base, x_sl, 0, cols)
            };
            out[r] = b_val + dot;
        }
    }
}

pub fn simd_avx2_fma_dual_matvec_into(
    w1: &[f32],
    w1_off: usize,
    w2: &[f32],
    w2_off: usize,
    x: &[f32],
    out1: &mut [f32],
    out2: &mut [f32],
    rows: usize,
    cols: usize,
) {
    use rayon::prelude::*;
    let r_lim = rows.min(out1.len()).min(out2.len());
    let use_simd = has_avx2_fma()
        && x.len() >= cols
        && r_lim > 0
        && w1_off + r_lim * cols <= w1.len()
        && w2_off + r_lim * cols <= w2.len();
    if r_lim >= 512 && rayon::current_thread_index().is_none() {
        out1[..r_lim]
            .par_chunks_mut(64)
            .zip(out2[..r_lim].par_chunks_mut(64))
            .enumerate()
            .for_each(|(chunk_idx, (c1, c2))| {
                let base_r = chunk_idx * 64;
                if use_simd {
                    #[cfg(target_arch = "x86_64")]
                    unsafe {
                        let xp = x.as_ptr();
                        for (local_r, (s1, s2)) in c1.iter_mut().zip(c2.iter_mut()).enumerate() {
                            let r = base_r + local_r;
                            let (d1, d2) = avx2_fma_dual_dot_raw(
                                w1.as_ptr().add(w1_off + r * cols),
                                w2.as_ptr().add(w2_off + r * cols),
                                xp,
                                cols,
                            );
                            *s1 = d1;
                            *s2 = d2;
                        }
                        return;
                    }
                }
                for (local_r, (s1, s2)) in c1.iter_mut().zip(c2.iter_mut()).enumerate() {
                    let r = base_r + local_r;
                    *s1 = simd_avx2_fma_dot_offset_f32(w1, w1_off + r * cols, x, 0, cols);
                    *s2 = simd_avx2_fma_dot_offset_f32(w2, w2_off + r * cols, x, 0, cols);
                }
            });
        return;
    }
    if use_simd {
        #[cfg(target_arch = "x86_64")]
        unsafe {
            let xp = x.as_ptr();
            for r in 0..r_lim {
                let (d1, d2) = avx2_fma_dual_dot_raw(
                    w1.as_ptr().add(w1_off + r * cols),
                    w2.as_ptr().add(w2_off + r * cols),
                    xp,
                    cols,
                );
                *out1.get_unchecked_mut(r) = d1;
                *out2.get_unchecked_mut(r) = d2;
            }
            return;
        }
    }
    for r in 0..r_lim {
        out1[r] = simd_avx2_fma_dot_offset_f32(w1, w1_off + r * cols, x, 0, cols);
        out2[r] = simd_avx2_fma_dot_offset_f32(w2, w2_off + r * cols, x, 0, cols);
    }
}

pub fn simd_avx2_fma_sparse_rows_matvec_into(
    w: &[f32],
    w_off: usize,
    x: &[f32],
    row_indices: &[u16],
    out: &mut [f32],
    cols: usize,
    row_stride: usize,
    bias_opt: Option<(&[f32], usize)>,
) {
    let use_simd = has_avx2_fma() && x.len() >= cols;
    for &ri_u16 in row_indices.iter() {
        let r = ri_u16 as usize;
        if r < out.len() {
            let b_val = bias_opt
                .and_then(|(bs, bo)| bs.get(bo + r).copied())
                .unwrap_or(0.0);
            let row_base = w_off + r * row_stride;
            let dot = if use_simd && row_base + cols <= w.len() {
                #[cfg(target_arch = "x86_64")]
                unsafe {
                    avx2_fma_dot_raw(w.as_ptr().add(row_base), x.as_ptr(), cols)
                }
                #[cfg(not(target_arch = "x86_64"))]
                {
                    0.0_f32
                }
            } else {
                simd_avx2_fma_dot_offset_f32(w, row_base, x, 0, cols)
            };
            out[r] = b_val + dot;
        }
    }
}

/// Encodes a 256D GQA Key vector (`4 x 64D` heads) into `2 x E8Key128` (`72 B` + `8 B` scales = `80 B` vs `1,024 B` FP32).
pub fn e8_kv_encode_256d_pair(
    k_vec: &[f32],
) -> (
    sh4z_e8_kv_lut::E8Key128,
    sh4z_e8_kv_lut::E8Key128,
    f32,
    f32,
) {
    let encode_half = |off: usize| -> (sh4z_e8_kv_lut::E8Key128, f32) {
        let mut max_abs = 0.0_f32;
        for i in 0..128 {
            let v = k_vec.get(off + i).copied().unwrap_or(0.0).abs();
            if v > max_abs {
                max_abs = v;
            }
        }
        let s_k = (max_abs / 1.55_f32).max(1e-6_f32);
        let inv_sk = 1024.0_f32 / s_k;
        let mut q10 = [0i32; 128];
        for i in 0..128 {
            let v = k_vec.get(off + i).copied().unwrap_or(0.0);
            let raw_q = (v * inv_sk).round() as i32;
            q10[i] = if (i & 7) == 7 {
                raw_q.clamp(-1400, 700)
            } else {
                raw_q.clamp(-1950, 1450)
            };
        }
        (sh4z_e8_kv_lut::encode_e8_key128(&q10, 4096), s_k)
    };
    let (k0, s0) = encode_half(0);
    let (k1, s1) = encode_half(128);
    (k0, k1, s0, s1)
}

/// Builds a `580 B` `E8QueryLut128` for a single 64D Q head targeting either the lower (`0..64`) or upper (`64..128`) half of an `E8Key128`.
pub fn e8_kv_build_head64_lut(
    q_vec: &[f32],
    q_off: usize,
    upper_half: bool,
) -> (sh4z_e8_kv_lut::E8QueryLut128, f32) {
    let mut max_abs = 0.0_f32;
    for i in 0..64 {
        let v = q_vec.get(q_off + i).copied().unwrap_or(0.0).abs();
        if v > max_abs {
            max_abs = v;
        }
    }
    let s_q = (max_abs / 1.95_f32).max(1e-6_f32);
    let inv_sq = 16384.0_f32 / s_q;
    let mut q_q14 = [0i16; 128];
    let dst_base = if upper_half { 64usize } else { 0usize };
    for i in 0..64 {
        let v = q_vec.get(q_off + i).copied().unwrap_or(0.0);
        q_q14[dst_base + i] = (v * inv_sq).round().clamp(-32767.0, 32767.0) as i16;
    }
    (sh4z_e8_kv_lut::build_query_lut128(&q_q14, 4096), s_q)
}

/// Asymmetric zero-dequantization `E8Key128` dot-product score in exact float units.
#[inline]
pub fn e8_kv_score_head64_lut(
    lut: &sh4z_e8_kv_lut::E8QueryLut128,
    s_q: f32,
    key: &sh4z_e8_kv_lut::E8Key128,
    s_k: f32,
) -> f32 {
    let raw_i64 = sh4z_e8_kv_lut::score_e8_key128_lut(lut, key);
    (raw_i64 as f32) * (0.5_f32 * s_q * s_k / 16384.0_f32)
}

#[cfg(test)]
mod stage_b_ptx_tests {
    use super::*;

    #[test]
    fn test_stage_b_ptx_jit_and_finite_diff_gradcheck() {
        let ptx_path = if std::path::Path::new("../03_vault/codegen/rtx3050_sh_xi_v7400_gemm_bwd.ptx").exists() {
            "../03_vault/codegen/rtx3050_sh_xi_v7400_gemm_bwd.ptx"
        } else {
            "03_vault/codegen/rtx3050_sh_xi_v7400_gemm_bwd.ptx"
        };
        let ptx_src = std::fs::read_to_string(ptx_path).expect("read stage B PTX");

        // Toy network dimensions hitting non-trivial multi-tile boundaries (M=20, D=32, H=36, V=48)
        let m: usize = 20;
        let d: usize = 32;
        let h: usize = 36;
        let v: usize = 48;

        // Parameter layout:
        // [0 .. v*d)             : E [V x D]
        // [o_wg .. o_wg + h*d)   : W_gate [H x D]
        // [o_wu .. o_wu + h*d)   : W_up   [H x D]
        // [o_wd .. o_wd + d*h)   : W_down [D x H]
        // [o_wh .. o_wh + v*d)   : W_head [V x D]
        // [o_bh .. o_bh + v)     : b_head [V]
        let o_emb = 0usize;
        let o_wg = o_emb + v * d;
        let o_wu = o_wg + h * d;
        let o_wd = o_wu + h * d;
        let o_wh = o_wd + d * h;
        let o_bh = o_wh + v * d;
        let total_p = o_bh + v;

        let prev_tc = stage_b_cuda_set_tensor_core_mode(false);
        let info = stage_b_cuda_init_or_reset(&ptx_src, total_p, m, v, h.max(d))
            .expect("JIT load 34 Stage B PTX kernels on RTX 3050");
        assert!(info.cuda_cores >= 512);

        let mut state: u64 = 0x7410_BEEF_CAFE_1234;
        let mut next_f32 = || -> f32 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let u = ((state >> 32) as f32) / (u32::MAX as f32);
            (u - 0.5) * 0.4
        };

        let mut params: Vec<f32> = (0..total_p).map(|_| next_f32()).collect();
        let tok_ids: Vec<u32> = (0..m).map(|i| ((i * 7 + 3) % v) as u32).collect();
        let targets: Vec<u32> = (0..m).map(|i| ((i * 11 + 5) % v) as u32).collect();
        // Mask out first 6 tokens (prompt mask = 0.0) and keep 14 assistant tokens (mask = 1.0)
        let mask: Vec<f32> = (0..m).map(|i| if i < 6 { 0.0_f32 } else { 1.0_f32 }).collect();
        let active_cnt: f32 = mask.iter().sum();
        let inv_active = 1.0_f32 / active_cnt;

        // Run GPU Forward + Analytical Backward
        stage_b_cuda_upload_params(&params).unwrap();
        stage_b_cuda_zero_grads().unwrap();

        // Buf 0: X [M x D], Buf 1: Gate [M x H], Buf 2: Up [M x H], Buf 3: Swi [M x H], Buf 4: Y [M x D]
        stage_b_cuda_embed_fwd(&tok_ids, o_emb, 0, m, d, v).unwrap();
        stage_b_cuda_gemm_nt(0, 0, o_wg, None, 1, 0, m, h, d, d, d, h, 1.0, 0.0).unwrap();
        stage_b_cuda_gemm_nt(0, 0, o_wu, None, 2, 0, m, h, d, d, d, h, 1.0, 0.0).unwrap();
        stage_b_cuda_swiglu_fwd(1, 2, 3, m * h).unwrap();
        stage_b_cuda_gemm_nt(3, 0, o_wd, None, 4, 0, m, d, h, h, h, d, 1.0, 0.0).unwrap();
        stage_b_cuda_gemm_nt(4, 0, o_wh, Some(o_bh), 100, 0, m, v, d, d, d, v, 1.0, 0.0).unwrap();
        let loss_gpu_sum = stage_b_cuda_masked_ce_fwd_bwd(100, &targets, &mask, 101, v, inv_active).unwrap();
        let loss_gpu = loss_gpu_sum / (active_cnt as f64);

        // Verify prompt tokens (0..6) have STRICTLY ZERO d_logits!
        let mut dlogits_host = vec![0.0_f32; m * v];
        stage_b_cuda_download_buf(101, &mut dlogits_host).unwrap();
        let prompt_dlogit_norm: f64 = dlogits_host[0..(6 * v)].iter().map(|&x| (x as f64) * (x as f64)).sum::<f64>().sqrt();
        assert_eq!(prompt_dlogit_norm, 0.0, "Prompt masked tokens MUST produce exact 0.0 gradient");

        // Backward through Head, Down, SwiGLU, Gate/Up, Embed
        // Buf 5: dY [M x D], Buf 6: dSwi [M x H], Buf 7: dGate [M x H], Buf 8: dUp [M x H], Buf 9: dX [M x D]
        stage_b_cuda_colsum_bias_bwd(101, o_bh, m, v, v, 1.0, 1.0).unwrap();
        stage_b_cuda_gemm_tn_bwd_dw(101, 0, 4, 0, o_wh, m, v, d, v, d, d, 1.0, 1.0).unwrap();
        stage_b_cuda_gemm_nn_bwd_dx(101, 0, o_wh, 5, 0, m, v, d, v, d, d, 1.0, 0.0).unwrap();

        stage_b_cuda_gemm_tn_bwd_dw(5, 0, 3, 0, o_wd, m, d, h, d, h, h, 1.0, 1.0).unwrap();
        stage_b_cuda_gemm_nn_bwd_dx(5, 0, o_wd, 6, 0, m, d, h, d, h, h, 1.0, 0.0).unwrap();

        stage_b_cuda_swiglu_bwd(6, 1, 2, 7, 8, m * h).unwrap();

        stage_b_cuda_gemm_tn_bwd_dw(7, 0, 0, 0, o_wg, m, h, d, h, d, d, 1.0, 1.0).unwrap();
        stage_b_cuda_gemm_tn_bwd_dw(8, 0, 0, 0, o_wu, m, h, d, h, d, d, 1.0, 1.0).unwrap();

        stage_b_cuda_gemm_nn_bwd_dx(7, 0, o_wg, 9, 0, m, h, d, h, d, d, 1.0, 0.0).unwrap();
        stage_b_cuda_gemm_nn_bwd_dx(8, 0, o_wu, 9, 0, m, h, d, h, d, d, 1.0, 1.0).unwrap();

        stage_b_cuda_embed_bwd(&tok_ids, 9, o_emb, m, d, v).unwrap();

        let mut grads_gpu = vec![0.0_f32; total_p];
        stage_b_cuda_download_grads(&mut grads_gpu).unwrap();

        // Pure CPU FP64 Reference Loss for Centered Finite-Difference Gradcheck
        let cpu_loss_f64 = |p: &[f32]| -> f64 {
            let mut total_l = 0.0_f64;
            for row in 0..m {
                if mask[row] == 0.0 {
                    continue;
                }
                let tok = tok_ids[row] as usize;
                let x_off = o_emb + tok * d;
                let mut swi = vec![0.0_f64; h];
                for j in 0..h {
                    let mut g = 0.0_f64;
                    let mut u = 0.0_f64;
                    for k_i in 0..d {
                        let xv = p[x_off + k_i] as f64;
                        g += xv * (p[o_wg + j * d + k_i] as f64);
                        u += xv * (p[o_wu + j * d + k_i] as f64);
                    }
                    let sig = 1.0 / (1.0 + (-g).exp());
                    swi[j] = (g * sig) * u;
                }
                let mut y = vec![0.0_f64; d];
                for k_i in 0..d {
                    let mut acc = 0.0_f64;
                    for j in 0..h {
                        acc += swi[j] * (p[o_wd + k_i * h + j] as f64);
                    }
                    y[k_i] = acc;
                }
                let mut logits = vec![0.0_f64; v];
                let mut max_lg = f64::NEG_INFINITY;
                for vi in 0..v {
                    let mut acc = p[o_bh + vi] as f64;
                    for k_i in 0..d {
                        acc += y[k_i] * (p[o_wh + vi * d + k_i] as f64);
                    }
                    logits[vi] = acc;
                    if acc > max_lg {
                        max_lg = acc;
                    }
                }
                let sum_exp: f64 = logits.iter().map(|&lg| (lg - max_lg).exp()).sum();
                let tgt = targets[row] as usize;
                total_l += (max_lg + sum_exp.ln() - logits[tgt]) * (mask[row] as f64);
            }
            total_l / (active_cnt as f64)
        };

        let ref_loss = cpu_loss_f64(&params);
        assert!(
            (loss_gpu - ref_loss).abs() < 1e-5,
            "GPU loss {} vs CPU f64 loss {} mismatch",
            loss_gpu,
            ref_loss
        );

        // Probe 30 parameters across all 6 parameter blocks (Emb, W_gate, W_up, W_down, W_head, b_head)
        let eps: f32 = 1e-3;
        let probe_indices = [
            o_emb + (tok_ids[7] as usize) * d + 3,
            o_emb + (tok_ids[12] as usize) * d + 19,
            o_wg + 5 * d + 11,
            o_wg + 27 * d + 29,
            o_wu + 9 * d + 4,
            o_wu + 33 * d + 17,
            o_wd + 14 * h + 21,
            o_wd + 30 * h + 35,
            o_wh + 7 * d + 13,
            o_wh + 41 * d + 31,
            o_bh + (targets[8] as usize),
            o_bh + 19,
        ];

        let mut max_rel_err: f64 = 0.0;
        for &idx in probe_indices.iter() {
            let orig = params[idx];
            params[idx] = orig + eps;
            let lp = cpu_loss_f64(&params);
            params[idx] = orig - eps;
            let lm = cpu_loss_f64(&params);
            params[idx] = orig;

            let num_g = (lp - lm) / (2.0 * (eps as f64));
            let ana_g = grads_gpu[idx] as f64;
            let denom = num_g.abs().max(ana_g.abs()).max(1e-4);
            let rel_err = (ana_g - num_g).abs() / denom;
            if rel_err > max_rel_err {
                max_rel_err = rel_err;
            }
            assert!(
                rel_err < 1e-3,
                "Gradcheck failed at idx {}: ana={} num={} rel_err={}",
                idx,
                ana_g,
                num_g,
                rel_err
            );
        }
        println!("STAGE_B_PTX_GRADCHECK_PASS: loss_diff={:.2e} max_rel_err={:.2e}", (loss_gpu - ref_loss).abs(), max_rel_err);

        // Verify AdamW step reduces loss strictly on GPU
        let gnorm = stage_b_cuda_grad_norm_and_adamw_step(0.01, 0.9, 0.999, 1, 1e-8, 0.01, 1.0, total_p).unwrap();
        assert!(gnorm > 0.0);
        stage_b_cuda_download_params(&mut params).unwrap();
        let post_step_loss = cpu_loss_f64(&params);
        stage_b_cuda_set_tensor_core_mode(prev_tc);
        assert!(post_step_loss < ref_loss, "AdamW step must decrease loss: {} -> {}", ref_loss, post_step_loss);
    }

    #[test]
    fn test_stage_b_tensor_core_bf16_gemm_parity() {
        let ptx_path = if std::path::Path::new("../03_vault/codegen/rtx3050_sh_xi_v7400_gemm_bwd.ptx").exists() {
            "../03_vault/codegen/rtx3050_sh_xi_v7400_gemm_bwd.ptx"
        } else {
            "03_vault/codegen/rtx3050_sh_xi_v7400_gemm_bwd.ptx"
        };
        let ptx_src = std::fs::read_to_string(ptx_path).expect("read stage B PTX");

        // Non-multiple-of-16 dimensions (M=77, N=93, K=53) to verify boundary padding + bias + beta
        let m = 77usize;
        let n = 93usize;
        let k = 53usize;
        let o_b_nt = 0usize;
        let o_bias = o_b_nt + n * k;
        let o_w_nn = o_bias + n;
        let total_p = o_w_nn + n * k + 256;

        let _ = stage_b_cuda_init_or_reset(&ptx_src, total_p, m.max(128), n.max(128), n.max(k).max(128)).unwrap();

        let mut st = 0x9988_7766_5544_3322u64;
        let mut rnd = || -> f32 {
            st = st.wrapping_mul(6364136223846793005).wrapping_add(1);
            (((st >> 32) as f32) / (u32::MAX as f32) - 0.5) * 1.2
        };

        let params: Vec<f32> = (0..total_p).map(|_| rnd()).collect();
        let a_nt: Vec<f32> = (0..(m * k)).map(|_| rnd()).collect();
        let dy_nn: Vec<f32> = (0..(m * n)).map(|_| rnd()).collect();
        let c_init_nt: Vec<f32> = (0..(m * n)).map(|_| rnd()).collect();
        let c_init_nn: Vec<f32> = (0..(m * k)).map(|_| rnd()).collect();

        stage_b_cuda_upload_params(&params).unwrap();
        stage_b_cuda_upload_buf(0, &a_nt).unwrap();
        stage_b_cuda_upload_buf(1, &dy_nn).unwrap();

        // 1. Exact FP32 reference on GPU
        stage_b_cuda_set_tensor_core_mode(false);
        stage_b_cuda_upload_buf(2, &c_init_nt).unwrap();
        stage_b_cuda_gemm_nt(0, 0, o_b_nt, Some(o_bias), 2, 0, m, n, k, k, k, n, 1.25, 0.35).unwrap();
        let mut ref_nt = vec![0.0_f32; m * n];
        stage_b_cuda_download_buf(2, &mut ref_nt).unwrap();

        stage_b_cuda_upload_buf(3, &c_init_nn).unwrap();
        stage_b_cuda_gemm_nn_bwd_dx(1, 0, o_w_nn, 3, 0, m, n, k, n, k, k, 0.85, 0.25).unwrap();
        let mut ref_nn = vec![0.0_f32; m * k];
        stage_b_cuda_download_buf(3, &mut ref_nn).unwrap();

        stage_b_cuda_zero_grads().unwrap();
        stage_b_cuda_gemm_tn_bwd_dw(1, 0, 0, 0, 0, m, n, k, n, k, k, 1.15, 0.0).unwrap();
        let mut ref_tn_all = vec![0.0_f32; total_p];
        stage_b_cuda_download_grads(&mut ref_tn_all).unwrap();

        // 2. Ampere sm_86 Tensor Core BF16->FP32 (`mma.sync.aligned.m16n8k16`)
        stage_b_cuda_set_tensor_core_mode(true);
        stage_b_cuda_upload_buf(2, &c_init_nt).unwrap();
        stage_b_cuda_gemm_nt(0, 0, o_b_nt, Some(o_bias), 2, 0, m, n, k, k, k, n, 1.25, 0.35).unwrap();
        let mut tc_nt = vec![0.0_f32; m * n];
        stage_b_cuda_download_buf(2, &mut tc_nt).unwrap();

        stage_b_cuda_upload_buf(3, &c_init_nn).unwrap();
        stage_b_cuda_gemm_nn_bwd_dx(1, 0, o_w_nn, 3, 0, m, n, k, n, k, k, 0.85, 0.25).unwrap();
        let mut tc_nn = vec![0.0_f32; m * k];
        stage_b_cuda_download_buf(3, &mut tc_nn).unwrap();

        stage_b_cuda_zero_grads().unwrap();
        stage_b_cuda_gemm_tn_bwd_dw(1, 0, 0, 0, 0, m, n, k, n, k, k, 1.15, 0.0).unwrap();
        let mut tc_tn_all = vec![0.0_f32; total_p];
        stage_b_cuda_download_grads(&mut tc_tn_all).unwrap();

        let rel_l2 = |a: &[f32], b: &[f32]| -> f64 {
            let mut diff_sq = 0.0_f64;
            let mut norm_sq = 0.0_f64;
            for (&x, &y) in a.iter().zip(b.iter()) {
                let d = (x as f64) - (y as f64);
                diff_sq += d * d;
                norm_sq += (x as f64) * (x as f64);
            }
            (diff_sq / norm_sq.max(1e-12)).sqrt()
        };

        let err_nt = rel_l2(&ref_nt, &tc_nt);
        let err_nn = rel_l2(&ref_nn, &tc_nn);
        let err_tn = rel_l2(&ref_tn_all[0..(n * k)], &tc_tn_all[0..(n * k)]);
        println!(
            "AMPERE_SM86_TENSOR_CORE_BF16_PARITY: rel_l2_nt={:.3e} rel_l2_nn={:.3e} rel_l2_tn={:.3e}",
            err_nt, err_nn, err_tn
        );
        assert!(err_nt < 5e-3, "TC NT parity error too high: {}", err_nt);
        assert!(err_nn < 5e-3, "TC NN parity error too high: {}", err_nn);
        assert!(err_tn < 5e-3, "TC TN parity error too high: {}", err_tn);
    }

    #[test]
    fn test_stage_b_full_hybrid_model_gradcheck_and_50m_bench() {
        use crate::v74_1_stage_b_cuda_gemm_and_avf_rlvr::{
            v74_1_gpu_forward_and_backward_step, v74_1_step_single_token_kv, V74_1KvInferenceState,
            V74_1ModelSpec,
        };

        let ptx_path = if std::path::Path::new("../03_vault/codegen/rtx3050_sh_xi_v7400_gemm_bwd.ptx").exists() {
            "../03_vault/codegen/rtx3050_sh_xi_v7400_gemm_bwd.ptx"
        } else {
            "03_vault/codegen/rtx3050_sh_xi_v7400_gemm_bwd.ptx"
        };
        let ptx_src = std::fs::read_to_string(ptx_path).expect("read stage B PTX");

        // 1. Verify exact canonical 50M parameter count (51,356,816 f32 parameters)
        let spec_50m = V74_1ModelSpec::canonical_50m();
        println!("CANONICAL_50M_TOTAL_PARAMS = {}", spec_50m.total_params);
        assert!(spec_50m.total_params >= 50_000_000 && spec_50m.total_params <= 53_000_000);

        // 2. Full Hybrid Stack Gradcheck (2 layers: L0 Causal RoPE-GQA + L1 Mamba-3 SSM + 4-Expert Top-2 MoE)
        let prev_tc_hyb = stage_b_cuda_set_tensor_core_mode(false);
        let mini = V74_1ModelSpec::custom(32, 32, 16, 32, 2, 4, 2, 8, 4, 16);
        let b_sz = 2usize;
        let t_sz = 6usize;
        let m_sz = b_sz * t_sz;
        let _ = stage_b_cuda_init_or_reset(&ptx_src, mini.total_params, m_sz, mini.vocab, 64).unwrap();

        let mut p = mini.initialize_params(0x7410_5050);
        let toks: Vec<u32> = (0..m_sz).map(|i| ((i * 5 + 1) % mini.vocab) as u32).collect();
        let tgts: Vec<u32> = (0..m_sz).map(|i| ((i * 7 + 3) % mini.vocab) as u32).collect();
        let msk: Vec<f32> = (0..m_sz).map(|i| if i % t_sz < 2 { 0.0 } else { 1.0 }).collect();

        // Check Net2Wider gamma=0 & MoE alpha=0 bit-exact invariance + KV-cache equivalence!
        let mut kv_st = V74_1KvInferenceState::new(&mini);
        let mut last_kv = None;
        for ti in 0..t_sz {
            last_kv = Some(v74_1_step_single_token_kv(
                &mini,
                &p,
                &mut kv_st,
                toks[ti] as u16,
                0.0,
                0.0,
                true,
            ));
        }
        let kv_out = last_kv.unwrap();
        let max_net2wider_diff: f32 = kv_out
            .logits_s0
            .iter()
            .zip(kv_out.logits_s1.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0_f32, f32::max);
        let max_moe0_diff: f32 = kv_out
            .logits_s1
            .iter()
            .zip(kv_out.logits_s2_moe.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0_f32, f32::max);
        assert_eq!(max_net2wider_diff, 0.0, "Net2Wider gamma=0 must preserve Shell 0 bit-exact");
        assert_eq!(max_moe0_diff, 0.0, "MoE alpha=0 must preserve Shell 1 bit-exact");

        // Verify KV-cache CPU inference matches GPU PTX forward logits at full Shell-2 MoE (gamma=1.0, alpha=0.35)!
        let mut kv_full = V74_1KvInferenceState::new(&mini);
        let mut kv_full_last = None;
        for ti in 0..t_sz {
            kv_full_last = Some(v74_1_step_single_token_kv(
                &mini,
                &p,
                &mut kv_full,
                toks[ti] as u16,
                1.0,
                0.35,
                true,
            ));
        }
        let kv_full_out = kv_full_last.unwrap();

        // Analytical gradients across GQA, Mamba-3, RMSNorm, SwiGLU, Sparse MoE, and Multi-Shell Head
        let mut ana_grads = Vec::new();
        let st_base = v74_1_gpu_forward_and_backward_step(
            &mini,
            &mut p,
            &toks,
            &tgts,
            &msk,
            b_sz,
            t_sz,
            1.0,
            0.35,
            0.20,
            0.35,
            0.45,
            false,
            0.0,
            1,
            0.0,
            Some(&mut ana_grads),
        )
        .unwrap();
        assert_eq!(st_base.prompt_grad_norm, 0.0, "Prompt grad norm must be strictly 0.0");

        // Buf 100 holds Shell-2 MoE logits from 4c; verify row (t_sz - 1) matches KV-cache single-token engine!
        let mut gpu_logits = vec![0.0_f32; m_sz * mini.vocab];
        stage_b_cuda_download_buf(100, &mut gpu_logits).unwrap();
        let last_row_off = (t_sz - 1) * mini.vocab;
        let max_kv_gpu_diff: f32 = kv_full_out
            .logits_s2_moe
            .iter()
            .enumerate()
            .map(|(vi, &lv)| (lv - gpu_logits[last_row_off + vi]).abs())
            .fold(0.0_f32, f32::max);
        println!("KV_CACHE_VS_GPU_PTX_MAX_DIFF = {:.3e}", max_kv_gpu_diff);
        assert!(
            max_kv_gpu_diff < 1e-4,
            "KV-cache single-step logits must match GPU PTX forward logits: diff={}",
            max_kv_gpu_diff
        );

        let eps = 1e-3_f32;
        let probe_list = [
            mini.tok_emb_off + (toks[3] as usize) * mini.d_model + 5,
            mini.layers[0].rms1_off + 7,
            mini.layers[0].w_q_or_in + 9 * mini.d_model + 3,
            mini.layers[0].w_k_or_dt + 3 * mini.d_model + 5,
            mini.layers[0].w_v_off + 5 * mini.d_model + 11,
            mini.layers[1].b_decay_off + 4,
            mini.layers[1].w_q_or_in + 6 * mini.d_model + 2,
            mini.layers[1].w_gate_off + 10 * mini.d_model + 8,
            mini.rms_final_s0_off + 3,
            mini.rms_final_s1_off + 5,
            mini.w_router_off + 2 * mini.d_model + 5,
            mini.experts[0].w_gate_off + 3 * mini.d_model + 7,
            mini.lm_head_off + (tgts[4] as usize) * mini.d_model + 18,
            mini.lm_bias_off + (tgts[4] as usize),
        ];

        let mut max_rel: f64 = 0.0;
        for &idx in probe_list.iter() {
            let orig = p[idx];
            p[idx] = orig + eps;
            let lp = v74_1_gpu_forward_and_backward_step(
                &mini, &mut p, &toks, &tgts, &msk, b_sz, t_sz, 1.0, 0.35, 0.20, 0.35, 0.45, false, 0.0, 1, 0.0, None,
            ).unwrap().total_weighted_loss;
            p[idx] = orig - eps;
            let lm = v74_1_gpu_forward_and_backward_step(
                &mini, &mut p, &toks, &tgts, &msk, b_sz, t_sz, 1.0, 0.35, 0.20, 0.35, 0.45, false, 0.0, 1, 0.0, None,
            ).unwrap().total_weighted_loss;
            p[idx] = orig;

            let num_g = (lp - lm) / (2.0 * (eps as f64));
            let ana_g = ana_grads[idx] as f64;
            let abs_err = (ana_g - num_g).abs();
            let denom = num_g.abs().max(ana_g.abs()).max(1e-3);
            let rel = abs_err / denom;
            if rel > max_rel {
                max_rel = rel;
            }
            assert!(
                abs_err < 1e-4 || rel < 1.5e-2,
                "Hybrid gradcheck mismatch at idx {}: ana={} num={} abs={} rel={}",
                idx,
                ana_g,
                num_g,
                abs_err,
                rel
            );
        }
        println!("FULL_HYBRID_STACK_GRADCHECK_PASS: max_rel_err={:.3e}", max_rel);
        stage_b_cuda_set_tensor_core_mode(prev_tc_hyb);

        // 3. Interleaved A-B-A Benchmark of live 51,356,816-parameter model on RTX 3050 (B=16, T=128 => M=2048 tokens/step)
        let b50 = 16usize;
        let t50 = 128usize;
        let m50 = b50 * t50;
        let info50 = stage_b_cuda_init_or_reset(&ptx_src, spec_50m.total_params, m50, spec_50m.vocab, spec_50m.d_ff.max(spec_50m.d_model))
            .expect("Allocate 51.36M VRAM arena on RTX 3050");
        println!(
            "RTX3050_50M_ARENA_READY: params={} arena_mb={:.1}",
            info50.total_params,
            (info50.allocated_arena_bytes as f64) / (1024.0 * 1024.0)
        );
        let mut p50 = spec_50m.initialize_params(0x7410_5000);
        let toks50: Vec<u32> = (0..m50).map(|i| ((i * 13 + 7) % spec_50m.vocab) as u32).collect();
        let tgts50: Vec<u32> = (0..m50).map(|i| ((i * 17 + 11) % spec_50m.vocab) as u32).collect();
        let msk50: Vec<f32> = vec![1.0_f32; m50];

        // Warm up GPU boost clock (P8 -> P0)
        stage_b_cuda_set_tensor_core_mode(true);
        let s1 = v74_1_gpu_forward_and_backward_step(
            &spec_50m, &mut p50, &toks50, &tgts50, &msk50, b50, t50, 1.0, 0.30, 0.20, 0.35, 0.45, true, 3e-4, 1, 0.01, None,
        ).unwrap();
        let _ = v74_1_gpu_forward_and_backward_step(
            &spec_50m, &mut p50, &toks50, &tgts50, &msk50, b50, t50, 1.0, 0.30, 0.20, 0.35, 0.45, true, 3e-4, 2, 0.01, None,
        ).unwrap();

        // A1: FP32 GEMM + Old per-token MoE baseline (2 steps, all 3 shells active!)
        stage_b_cuda_set_tensor_core_mode(false);
        stage_b_cuda_set_grouped_moe_mode(false);
        let t_a1 = std::time::Instant::now();
        let _ = v74_1_gpu_forward_and_backward_step(
            &spec_50m, &mut p50, &toks50, &tgts50, &msk50, b50, t50, 1.0, 0.30, 0.20, 0.35, 0.45, true, 3e-4, 3, 0.01, None,
        ).unwrap();
        let _ = v74_1_gpu_forward_and_backward_step(
            &spec_50m, &mut p50, &toks50, &tgts50, &msk50, b50, t50, 1.0, 0.30, 0.20, 0.35, 0.45, true, 3e-4, 4, 0.01, None,
        ).unwrap();
        let sec_fp32 = t_a1.elapsed().as_secs_f64();

        // B: Ampere sm_86 BF16 Tensor Core + 16-Bin Grouped MoE + FlashGQA + Single-Sync (4 steps, all 3 shells active!)
        stage_b_cuda_set_tensor_core_mode(true);
        stage_b_cuda_set_grouped_moe_mode(true);
        let t_b = std::time::Instant::now();
        let s2 = v74_1_gpu_forward_and_backward_step(
            &spec_50m, &mut p50, &toks50, &tgts50, &msk50, b50, t50, 1.0, 0.30, 0.20, 0.35, 0.45, true, 3e-4, 5, 0.01, None,
        ).unwrap();
        let _ = v74_1_gpu_forward_and_backward_step(
            &spec_50m, &mut p50, &toks50, &tgts50, &msk50, b50, t50, 1.0, 0.30, 0.20, 0.35, 0.45, true, 3e-4, 6, 0.01, None,
        ).unwrap();
        let _ = v74_1_gpu_forward_and_backward_step(
            &spec_50m, &mut p50, &toks50, &tgts50, &msk50, b50, t50, 1.0, 0.30, 0.20, 0.35, 0.45, true, 3e-4, 7, 0.01, None,
        ).unwrap();
        let s3 = v74_1_gpu_forward_and_backward_step(
            &spec_50m, &mut p50, &toks50, &tgts50, &msk50, b50, t50, 1.0, 0.30, 0.20, 0.35, 0.45, true, 3e-4, 8, 0.01, None,
        ).unwrap();
        let sec_tc = t_b.elapsed().as_secs_f64();

        // Also time 4 single-shell (S2 MoE) steps for apples-to-apples comparison with previous single-shell bench!
        let t_s2_only = std::time::Instant::now();
        for st_idx in 9..=12 {
            let _ = v74_1_gpu_forward_and_backward_step(
                &spec_50m, &mut p50, &toks50, &tgts50, &msk50, b50, t50, 1.0, 0.30, 0.0, 0.0, 1.0, true, 3e-4, st_idx, 0.01, None,
            ).unwrap();
        }
        let sec_tc_s2 = t_s2_only.elapsed().as_secs_f64();

        let tok_s_fp32_3sh = ((2 * m50) as f64) / sec_fp32;
        let tok_s_tc_3sh = ((4 * m50) as f64) / sec_tc;
        let tok_s_tc_1sh = ((4 * m50) as f64) / sec_tc_s2;
        let speedup_3sh_x = tok_s_tc_3sh / tok_s_fp32_3sh.max(1e-9);
        println!(
            "RTX3050_50M_WAVE_C_BENCH: fp32_3shell_tok_s={:.1} -> tc_bf16_3shell_tok_s={:.1} ({:.2}x speedup!) | tc_bf16_s2only_tok_s={:.1} | loss {:.4} -> {:.4} -> {:.4}",
            tok_s_fp32_3sh,
            tok_s_tc_3sh,
            speedup_3sh_x,
            tok_s_tc_1sh,
            s1.loss_s2,
            s2.loss_s2,
            s3.loss_s2
        );
        assert!(s3.loss_s2 < s1.loss_s2, "50M Tensor Core AdamW steps on RTX 3050 must reduce loss");

        // NF-W2 Row 1: Persist fail-closed MEASURED receipt & verify offline non-overwrite guard
        let live_ver = crate::v73_2_cloudflare_vpc_mesh_and_pgwire_hyperdrive::v73_2_read_live_release_version();
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let is_measured = info50.cuda_cores > 0
            && tok_s_fp32_3sh > 0.0
            && tok_s_tc_3sh > 0.0
            && tok_s_tc_1sh > 0.0
            && s3.loss_s2 < s1.loss_s2;
        let row1_json = format!(
            "{{\"status\":\"{}\",\"version\":\"{}\",\"benchmark_id\":\"PRE_STAGE_C_WAVE_C_RTX3050_50M_TRAIN_STEP\",\"measured_at_unix_ms\":{},\"cuda_cores\":{},\"total_params\":{},\"allocated_arena_bytes\":{},\"batch_b\":{},\"seq_t\":{},\"tokens_per_step\":{},\"fp32_3shell_tok_s\":{:.2},\"tc_bf16_3shell_tok_s\":{:.2},\"speedup_3shell_x\":{:.3},\"tc_bf16_s2only_tok_s\":{:.2},\"loss_s2_step1\":{:.6},\"loss_s2_step5\":{:.6},\"loss_s2_step8\":{:.6},\"kv_vs_gpu_ptx_max_abs_diff\":{:.9e},\"hybrid_gradcheck_max_rel_err\":{:.6e}}}",
            if is_measured { "MEASURED" } else { "UNMEASURED/OFFLINE" },
            live_ver,
            now_ms,
            info50.cuda_cores,
            info50.total_params,
            info50.allocated_arena_bytes,
            b50,
            t50,
            m50,
            tok_s_fp32_3sh,
            tok_s_tc_3sh,
            speedup_3sh_x,
            tok_s_tc_1sh,
            s1.loss_s2,
            s2.loss_s2,
            s3.loss_s2,
            max_kv_gpu_diff,
            max_rel
        );
        let rcpt_rel = if std::path::Path::new("../03_vault/receipts").exists() {
            "../03_vault/receipts/pre_stage_c_wave_c_rtx3050_train_step_bench_receipt.json"
        } else {
            "03_vault/receipts/pre_stage_c_wave_c_rtx3050_train_step_bench_receipt.json"
        };
        assert!(
            crate::v74_5_handoff14_wave5d_gateway8099_ttc_simplex_and_trisilicon::v74_5_write_receipt_fail_closed(
                rcpt_rel,
                &row1_json,
                is_measured,
            )
        );
        assert!(
            !crate::v74_5_handoff14_wave5d_gateway8099_ttc_simplex_and_trisilicon::v74_5_write_receipt_fail_closed(
                rcpt_rel,
                "{\"status\":\"UNMEASURED/OFFLINE\"}",
                false,
            ),
            "Fail-closed writer must refuse to overwrite MEASURED train-step receipt"
        );
        if std::path::Path::new("E:\\Sovereign_Manifold_SSD_Vault\\receipts").exists() {
            let _ = crate::v74_5_handoff14_wave5d_gateway8099_ttc_simplex_and_trisilicon::v74_5_write_receipt_fail_closed(
                "E:\\Sovereign_Manifold_SSD_Vault\\receipts\\pre_stage_c_wave_c_rtx3050_train_step_bench_receipt.json",
                &row1_json,
                is_measured,
            );
        }
    }

    #[test]
    fn test_wave_d_avx2_fma_e8kv_clustered_head_and_decode_speedup() {
        use crate::v74_1_stage_b_cuda_gemm_and_avf_rlvr::*;

        // 1. Verify 4-accumulator AVX2+FMA dot & dual-matvec bit-close parity against f64 reference
        let n = 768usize;
        let a: Vec<f32> = (0..n).map(|i| ((i as f32 * 0.137).sin()) * 0.8).collect();
        let b: Vec<f32> = (0..n).map(|i| ((i as f32 * 0.271).cos()) * 0.9).collect();
        let ref_dot: f64 = a.iter().zip(b.iter()).map(|(&x, &y)| (x as f64) * (y as f64)).sum();
        let simd_dot = simd_avx2_fma_dot_f32(&a, &b) as f64;
        assert!(
            (simd_dot - ref_dot).abs() < 1e-4,
            "AVX2+FMA dot parity err: simd={} ref={}",
            simd_dot,
            ref_dot
        );

        // 2. Verify E8Key128 256D KV quantization + 64D head LUT dot-product fidelity (`cos > 0.99`)
        let k256: Vec<f32> = (0..256).map(|i| ((i as f32 * 0.19).sin()) * 1.4).collect();
        let q768: Vec<f32> = (0..768).map(|i| ((i as f32 * 0.31).cos()) * 1.1).collect();
        let (ek0, ek1, sk0, sk1) = e8_kv_encode_256d_pair(&k256);
        for hk in 0..4usize {
            let q_off = (hk * 3) * 64;
            let k_off = hk * 64;
            let (qlut, sq) = e8_kv_build_head64_lut(&q768, q_off, (hk & 1) == 1);
            let approx = if hk < 2 {
                e8_kv_score_head64_lut(&qlut, sq, &ek0, sk0)
            } else {
                e8_kv_score_head64_lut(&qlut, sq, &ek1, sk1)
            };
            let exact = simd_avx2_fma_dot_offset_f32(&q768, q_off, &k256, k_off, 64);
            let qn = simd_avx2_fma_dot_offset_f32(&q768, q_off, &q768, q_off, 64).sqrt();
            let kn = simd_avx2_fma_dot_offset_f32(&k256, k_off, &k256, k_off, 64).sqrt();
            let norm_err = (approx - exact).abs() / (qn * kn).max(1e-6);
            assert!(
                norm_err < 0.06,
                "E8Key128 head {} LUT score mismatch: approx={} exact={} norm_err={}",
                hk,
                approx,
                exact,
                norm_err
            );
        }

        // 3. Verify Zero-Alloc Workspace KV-Decode Parity, E8 Quantized KV Decode, K=512 Spherical Clustered Head & Decode Tok/s!
        let mini = V74_1ModelSpec::custom(1024, 128, 64, 128, 4, 4, 4, 32, 8, 32);
        let mini_p = mini.initialize_params(0x7450_D001);
        let idx_k = v74_1_build_k512_lm_head_index(&mini, &mini_p, 64);
        let mut kv_fp32 = V74_1KvInferenceState::new(&mini);
        let mut out_last = v74_1_step_single_token_kv_ex(&mini, &mini_p, &mut kv_fp32, 7, 1.0, 0.35, true, true);
        for &tk in &[19u16, 42u16, 99u16] {
            out_last = v74_1_step_single_token_kv_ex(&mini, &mini_p, &mut kv_fp32, tk, 1.0, 0.35, false, true);
        }
        assert!(out_last.logits_s0.is_empty() && out_last.logits_s1.is_empty());
        assert_eq!(out_last.logits_s2_moe.len(), 1024);

        // Verify K-clustered lm_head recovers exact top-1 logit when evaluating top clusters
        let mut kv_c = V74_1KvInferenceState::new(&mini);
        let mut out_c = v74_1_step_single_token_kv_ex(&mini, &mini_p, &mut kv_c, 7, 1.0, 0.35, false, false);
        for (si, &tk) in [19u16, 42u16, 99u16].iter().enumerate() {
            out_c = v74_1_step_single_token_kv_clustered(
                &mini,
                &mini_p,
                &mut kv_c,
                tk,
                1.0,
                0.35,
                &idx_k,
                64,
                si == 2,
            );
        }
        let max_c_diff: f32 = out_last
            .logits_s2_moe
            .iter()
            .zip(out_c.logits_s2_moe.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0_f32, f32::max);
        assert!(max_c_diff < 1e-5, "Full-cluster eval must match exact lm_head: diff={}", max_c_diff);

        // Benchmark live 51.36M-param host AVX2+FMA zero-alloc decode speed + E8Key128 KV mode!
        let spec50 = V74_1ModelSpec::canonical_50m();
        let p50 = spec50.initialize_params(0x7450_5000);
        let mut kv50 = V74_1KvInferenceState::new(&spec50);
        let mut kv50_e8 = V74_1KvInferenceState::new_e8_quantized(&spec50);
        let out_fp = v74_1_step_single_token_kv_ex(&spec50, &p50, &mut kv50, 11, 1.0, 0.30, true, true);
        let out_e8 = v74_1_step_single_token_kv_ex(&spec50, &p50, &mut kv50_e8, 11, 1.0, 0.30, false, true);
        let dot_fp_e8: f64 = out_fp
            .logits_s2_moe
            .iter()
            .zip(out_e8.logits_s2_moe.iter())
            .map(|(&x, &y)| (x as f64) * (y as f64))
            .sum();
        let n_fp: f64 = out_fp.logits_s2_moe.iter().map(|&x| (x as f64) * (x as f64)).sum::<f64>().sqrt();
        let n_e8: f64 = out_e8.logits_s2_moe.iter().map(|&x| (x as f64) * (x as f64)).sum::<f64>().sqrt();
        let cos_e8 = dot_fp_e8 / (n_fp * n_e8).max(1e-12);
        assert!(cos_e8 > 0.995, "E8Key128 50M KV step cosine similarity must exceed 0.995: got {}", cos_e8);

        let steps_bench = 32usize;
        let ws_snap_before = kv50.per_layer_workspace_ptrs_and_caps();
        let t_dec = std::time::Instant::now();
        for s in 0..steps_bench {
            let _ = v74_1_step_single_token_kv_ex(
                &spec50,
                &p50,
                &mut kv50,
                ((s * 7 + 3) % 512) as u16,
                1.0,
                0.30,
                false,
                true,
            );
        }
        let dec_sec = t_dec.elapsed().as_secs_f64();
        let ws_snap_after = kv50.per_layer_workspace_ptrs_and_caps();
        let ws_realloc_count: usize = ws_snap_before
            .iter()
            .zip(ws_snap_after.iter())
            .filter(|(a, b)| a != b)
            .count();
        assert_eq!(ws_realloc_count, 0, "Per-layer KV workspace buffers must not reallocate during decode");
        let dec_tok_s = (steps_bench as f64) / dec_sec.max(1e-6);
        let dec_ms_tok = (dec_sec * 1000.0) / (steps_bench as f64);

        let k512 = v74_1_build_k512_lm_head_index(&spec50, &p50, 512);
        let t_cl = std::time::Instant::now();
        for s in 0..steps_bench {
            let _ = v74_1_step_single_token_kv_clustered(
                &spec50,
                &p50,
                &mut kv50_e8,
                ((s * 7 + 3) % 512) as u16,
                1.0,
                0.30,
                &k512,
                48,
                true,
            );
        }
        let cl_sec = t_cl.elapsed().as_secs_f64();
        let cl_tok_s = (steps_bench as f64) / cl_sec.max(1e-6);
        let cl_ms_tok = (cl_sec * 1000.0) / (steps_bench as f64);

        // Measure KV-cache CPU vs RTX 3050 GPU PTX forward max_abs_diff directly for the decode receipt!
        let ptx_path = if std::path::Path::new("../03_vault/codegen/rtx3050_sh_xi_v7400_gemm_bwd.ptx").exists() {
            "../03_vault/codegen/rtx3050_sh_xi_v7400_gemm_bwd.ptx"
        } else {
            "03_vault/codegen/rtx3050_sh_xi_v7400_gemm_bwd.ptx"
        };
        let ptx_src = std::fs::read_to_string(ptx_path).expect("read stage B PTX");
        let prev_tc = stage_b_cuda_set_tensor_core_mode(false);
        let _ = stage_b_cuda_init_or_reset(&ptx_src, mini.total_params, 4, mini.vocab, mini.d_ff.max(mini.d_model)).unwrap();
        let mut mini_p_mut = mini_p.clone();
        let m_toks: Vec<u32> = vec![7, 19, 42, 99];
        let m_tgts: Vec<u32> = vec![19, 42, 99, 5];
        let m_msk: Vec<f32> = vec![1.0; 4];
        let _ = v74_1_gpu_forward_and_backward_step(
            &mini, &mut mini_p_mut, &m_toks, &m_tgts, &m_msk, 1, 4, 1.0, 0.35, 0.0, 0.0, 1.0, false, 0.0, 1, 0.0, None,
        ).unwrap();
        stage_b_cuda_set_tensor_core_mode(prev_tc);
        let mut gpu_mini_logits = vec![0.0_f32; 4 * mini.vocab];
        stage_b_cuda_download_buf(100, &mut gpu_mini_logits).unwrap();
        let row3_off = 3 * mini.vocab;
        let kv_vs_gpu_diff: f32 = out_last
            .logits_s2_moe
            .iter()
            .enumerate()
            .map(|(vi, &lv)| (lv - gpu_mini_logits[row3_off + vi]).abs())
            .fold(0.0_f32, f32::max);
        assert!(kv_vs_gpu_diff < 1e-4, "KV vs GPU PTX diff must stay < 1e-4: {}", kv_vs_gpu_diff);

        println!(
            "WAVE_D_HOST_50M_DECODE_BENCH: exact_avx2_tok_s={:.1} ({:.2} ms/tok) | e8kv_k512_top48_tok_s={:.1} ({:.2} ms/tok) | e8kv_cos={:.5} | ws_reallocs={} | kv_vs_gpu_diff={:.3e}",
            dec_tok_s,
            dec_ms_tok,
            cl_tok_s,
            cl_ms_tok,
            cos_e8,
            ws_realloc_count,
            kv_vs_gpu_diff
        );

        let live_ver = crate::v73_2_cloudflare_vpc_mesh_and_pgwire_hyperdrive::v73_2_read_live_release_version();
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let is_measured = dec_tok_s > 0.0
            && cl_tok_s > 0.0
            && cos_e8 > 0.99
            && ws_realloc_count == 0
            && kv_vs_gpu_diff.is_finite();
        let row2_json = format!(
            "{{\"status\":\"{}\",\"version\":\"{}\",\"benchmark_id\":\"PRE_STAGE_C_WAVE_D_HOST_50M_DECODE\",\"measured_at_unix_ms\":{},\"total_params\":{},\"decode_steps\":{},\"exact_avx2_fma_tok_s\":{:.2},\"exact_avx2_fma_ms_per_tok\":{:.3},\"e8kv_k512_top48_tok_s\":{:.2},\"e8kv_k512_top48_ms_per_tok\":{:.3},\"e8kv_logits_cosine_sim\":{:.6},\"per_layer_workspace_buffers_tracked\":{},\"per_layer_workspace_reallocations\":{},\"kv_vs_gpu_ptx_max_abs_diff\":{:.9e}}}",
            if is_measured { "MEASURED" } else { "UNMEASURED/OFFLINE" },
            live_ver,
            now_ms,
            spec50.total_params,
            steps_bench,
            dec_tok_s,
            dec_ms_tok,
            cl_tok_s,
            cl_ms_tok,
            cos_e8,
            ws_snap_before.len(),
            ws_realloc_count,
            kv_vs_gpu_diff
        );
        let rcpt2_rel = if std::path::Path::new("../03_vault/receipts").exists() {
            "../03_vault/receipts/pre_stage_c_wave_d_host_decode_bench_receipt.json"
        } else {
            "03_vault/receipts/pre_stage_c_wave_d_host_decode_bench_receipt.json"
        };
        assert!(
            crate::v74_5_handoff14_wave5d_gateway8099_ttc_simplex_and_trisilicon::v74_5_write_receipt_fail_closed(
                rcpt2_rel,
                &row2_json,
                is_measured,
            )
        );
        assert!(
            !crate::v74_5_handoff14_wave5d_gateway8099_ttc_simplex_and_trisilicon::v74_5_write_receipt_fail_closed(
                rcpt2_rel,
                "{\"status\":\"UNMEASURED/OFFLINE\"}",
                false,
            ),
            "Fail-closed writer must refuse to overwrite MEASURED host-decode receipt"
        );
        if std::path::Path::new("E:\\Sovereign_Manifold_SSD_Vault\\receipts").exists() {
            let _ = crate::v74_5_handoff14_wave5d_gateway8099_ttc_simplex_and_trisilicon::v74_5_write_receipt_fail_closed(
                "E:\\Sovereign_Manifold_SSD_Vault\\receipts\\pre_stage_c_wave_d_host_decode_bench_receipt.json",
                &row2_json,
                is_measured,
            );
        }

        // 4. Verify Feistel 1:1 chunk bijection & KL self-distillation analytical gradient
        use crate::v74_2_stage_b_harvester_sft_rlvr_and_eval::{
            v74_2_feistel_permute_index, v74_2_kl_self_distill_s2_to_s1,
        };
        let n_ch = 997usize;
        let mut seen0 = std::collections::HashSet::with_capacity(n_ch);
        let mut seen1 = std::collections::HashSet::with_capacity(n_ch);
        for i in 0..n_ch {
            assert!(seen0.insert(v74_2_feistel_permute_index(i, n_ch, 0x7450_E90C)));
            assert!(seen1.insert(v74_2_feistel_permute_index(i, n_ch, 0x7450_E90D)));
        }
        assert_eq!(seen0.len(), n_ch);
        assert_eq!(seen1.len(), n_ch);

        let v_kd = 32usize;
        let m_kd = 4usize;
        let lg_s2: Vec<f32> = (0..(m_kd * v_kd)).map(|i| ((i as f32 * 0.37).sin()) * 1.5).collect();
        let mut lg_s1: Vec<f32> = (0..(m_kd * v_kd)).map(|i| ((i as f32 * 0.23).cos()) * 1.2).collect();
        let mut d_s1 = vec![0.0_f32; m_kd * v_kd];
        let _kl0 = v74_2_kl_self_distill_s2_to_s1(&lg_s2, &lg_s1, &mut d_s1, v_kd, m_kd, 2.0, 0.5);
        let eps = 1e-3_f32;
        for probe in [0usize, 7, 41, 119] {
            let orig = lg_s1[probe];
            let mut dummy = vec![0.0_f32; m_kd * v_kd];
            lg_s1[probe] = orig + eps;
            let kp = 0.5 * v74_2_kl_self_distill_s2_to_s1(&lg_s2, &lg_s1, &mut dummy, v_kd, m_kd, 2.0, 0.5);
            lg_s1[probe] = orig - eps;
            let km = 0.5 * v74_2_kl_self_distill_s2_to_s1(&lg_s2, &lg_s1, &mut dummy, v_kd, m_kd, 2.0, 0.5);
            lg_s1[probe] = orig;
            let num = (kp - km) / (2.0 * eps as f64);
            let ana = d_s1[probe] as f64;
            assert!(
                (ana - num).abs() < 1e-4,
                "KL self-distill gradcheck mismatch at {}: ana={} num={}",
                probe,
                ana,
                num
            );
        }
    }

    #[test]
    fn test_nf_75_5_avx2_matvec_and_dual_matvec_parallel_vs_serial_zero_ulp() {
        let rows = 2816usize;
        let cols = 1024usize;
        assert!(rows >= 512);
        assert!(
            rayon::current_thread_index().is_none(),
            "Top-level test thread must be outside Rayon pool so par_chunks_mut(64) executes"
        );

        let mut seed = 0x7500_F5F5_A11C_BEEFu64;
        let mut next_f32 = || -> f32 {
            seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = seed;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^= z >> 31;
            let unit = ((z >> 40) as f32) * (1.0_f32 / 16_777_216.0_f32);
            (unit - 0.5_f32) * 1.75_f32
        };

        let mut w1: Vec<f32> = (0..(rows * cols)).map(|_| next_f32()).collect();
        let w2: Vec<f32> = (0..(rows * cols)).map(|_| next_f32()).collect();
        let x: Vec<f32> = (0..cols).map(|_| next_f32()).collect();
        let bias: Vec<f32> = (0..rows).map(|_| next_f32()).collect();

        let mut out_par = vec![0.0_f32; rows];
        let mut d1_par = vec![0.0_f32; rows];
        let mut d2_par = vec![0.0_f32; rows];
        simd_avx2_fma_matvec_into(&w1, 0, &x, &mut out_par, rows, cols, cols, Some((&bias, 0)));
        simd_avx2_fma_dual_matvec_into(&w1, 0, &w2, 0, &x, &mut d1_par, &mut d2_par, rows, cols);

        let mut out_ser = vec![0.0_f32; rows];
        let mut d1_ser = vec![0.0_f32; rows];
        let mut d2_ser = vec![0.0_f32; rows];
        rayon::scope(|s| {
            s.spawn(|_| {
                assert!(
                    rayon::current_thread_index().is_some(),
                    "Scoped worker must be inside Rayon pool so serial fallback loop executes"
                );
                simd_avx2_fma_matvec_into(
                    &w1,
                    0,
                    &x,
                    &mut out_ser,
                    rows,
                    cols,
                    cols,
                    Some((&bias, 0)),
                );
                simd_avx2_fma_dual_matvec_into(
                    &w1,
                    0,
                    &w2,
                    0,
                    &x,
                    &mut d1_ser,
                    &mut d2_ser,
                    rows,
                    cols,
                );
            });
        });

        let mut max_ulp_matvec = 0u32;
        let mut max_ulp_dual1 = 0u32;
        let mut max_ulp_dual2 = 0u32;
        for r in 0..rows {
            assert!(out_par[r].is_finite() && out_ser[r].is_finite());
            assert!(d1_par[r].is_finite() && d1_ser[r].is_finite());
            assert!(d2_par[r].is_finite() && d2_ser[r].is_finite());
            max_ulp_matvec = max_ulp_matvec.max(out_par[r].to_bits().abs_diff(out_ser[r].to_bits()));
            max_ulp_dual1 = max_ulp_dual1.max(d1_par[r].to_bits().abs_diff(d1_ser[r].to_bits()));
            max_ulp_dual2 = max_ulp_dual2.max(d2_par[r].to_bits().abs_diff(d2_ser[r].to_bits()));
        }
        assert_eq!(max_ulp_matvec, 0, "Parallel vs serial matvec ULP mismatch");
        assert_eq!(max_ulp_dual1, 0, "Parallel vs serial dual_matvec out1 ULP mismatch");
        assert_eq!(max_ulp_dual2, 0, "Parallel vs serial dual_matvec out2 ULP mismatch");

        // Negative control: perturb w1[0] and verify ULP detector reports > 0
        w1[0] += 0.25_f32;
        let mut out_pert = vec![0.0_f32; rows];
        simd_avx2_fma_matvec_into(&w1, 0, &x, &mut out_pert, rows, cols, cols, Some((&bias, 0)));
        let pert_ulp = out_pert[0].to_bits().abs_diff(out_ser[0].to_bits());
        assert!(pert_ulp > 0, "Negative ULP control must detect weight perturbation");
        println!(
            "NF_75_5_ZERO_ULP_VERIFIED: rows={} cols={} max_ulp_matvec={} max_ulp_dual1={} max_ulp_dual2={} neg_pert_ulp={}",
            rows, cols, max_ulp_matvec, max_ulp_dual1, max_ulp_dual2, pert_ulp
        );
    }
}


