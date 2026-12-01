/* scx_omega_polymorph.bpf.c
 * ACT-Omega v74.4.0 (Track H13_T410 / Mainline T428)
 * Parameterized Linux 6.17+ sched_ext eBPF Policy & 16-Byte Shared Control Contract
 * Paired with Vesper OS v74.4.0 Hybrid Microkernel & Zero-LLM Q16.16 Hysteresis Tuner.
 */

typedef unsigned int __u32;
typedef unsigned long long __u64;

/* Shared 16-byte #[repr(C)] parameter block updated every 2.0 s by Rust Q16.16 tuner */
struct omega_sched_params {
    __u32 queue_scope;     /* 0 = Shared DSQ, 1 = PerSocket / Cluster DSQ */
    __u32 wake_boost_ns;   /* 0 ns (LongSlice/PerSocket) or 16,000,000 ns (WakeBoost) */
    __u32 slice_ns;        /* 5,000,000 ns (WakeBoost/PerSocket) or 20,000,000 ns (LongSlice) */
    __u32 idle_placement;  /* 1 = Prefer idle P/OoO core before E/LITTLE core */
};

#define OMEGA_DSQ_SHARED_BASE   0x04400000ULL
#define OMEGA_DSQ_SOCKET_BASE   0x04400100ULL
#define OMEGA_DEFAULT_SLICE_NS  5000000ULL
#define OMEGA_LONG_SLICE_NS     20000000ULL
#define OMEGA_WAKE_BOOST_NS     16000000ULL

static inline __u64 omega_clamp_slice_ns(__u32 raw_ns)
{
    if (raw_ns < 1000000U)
        return OMEGA_DEFAULT_SLICE_NS;
    if (raw_ns > OMEGA_LONG_SLICE_NS)
        return OMEGA_LONG_SLICE_NS;
    return (__u64)raw_ns;
}

static inline __u64 omega_select_dsq_id(const struct omega_sched_params *cfg, __u32 cpu_socket_id)
{
    if (!cfg || cfg->queue_scope == 0U)
        return OMEGA_DSQ_SHARED_BASE;
    return OMEGA_DSQ_SOCKET_BASE + (__u64)(cpu_socket_id & 15U);
}
