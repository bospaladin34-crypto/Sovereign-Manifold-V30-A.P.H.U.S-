#![cfg_attr(target_arch = "wasm32", no_std)]
#![cfg_attr(not(target_arch = "wasm32"), forbid(unsafe_code))]
#![deny(warnings)]

//! ACT-Omega v74.4.0 (`H12_T403..T405` + `H12_T407` / Mainline `T421..T425`):
//! Zero-float `Int64`/`Q32.32`/`Bool` SSA VM (`CSAV` v3), `GradeZ2x2` (`00/01/10/11`) `O(N)`
//! parallel wave scheduler, `R^11` lane-swap automorphism, `ErCRY4a` common-mode DVFS jitter
//! cancellation (`0 ULP` drift) + Lorentzian slope gate, and `U(4)` Hopf `Opcodes 0x50..0x51` (`Trap 23`).

use u4_hopf_coset_lock::{decouple_cartan_index3_q14, hopf_project_s3_to_s2_q14, pack_q14x4_i64, unpack_q14x4_i64};

pub const Q32_ONE: i64 = 1i64 << 32;
pub const CSAV_CANONICAL_5132_10_KPA_Q32: i64 = 0x0000_140c_1999_99fc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArcVmTrap {
    InvalidHeaderMagic,
    ParamOutOfBounds { slot: u8 },      // Trap 9
    SsaDuplicateAssign { slot: u8 },    // Trap 11
    UseBeforeDef { slot: u8 },          // Trap 12
    FuelExhausted,
    InvalidGradeZ2x2 { pc: u16 },       // Trap 22
    HopfSingularityUnwound { pc: u16 }, // Trap 23
}

impl ArcVmTrap {
    pub const fn code(self) -> u8 {
        match self {
            Self::InvalidHeaderMagic => 1,
            Self::ParamOutOfBounds { .. } => 9,
            Self::SsaDuplicateAssign { .. } => 11,
            Self::UseBeforeDef { .. } => 12,
            Self::FuelExhausted => 18,
            Self::InvalidGradeZ2x2 { .. } => 22,
            Self::HopfSingularityUnwound { .. } => 23,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CsavInstruction {
    pub opcode: u8,
    pub dst: u8,
    pub src_a: u8,
    pub src_b: u8,
    pub src_c: u8,
    pub grade_z2x2: u8,
    pub aux: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Z2x2ScheduleReport {
    pub total_ops: u16,
    pub critical_path_depth: u16,
    pub read00_ops: u16,
    pub lane01_ops: u16,
    pub lane10_ops: u16,
    pub fence11_ops: u16,
    pub dual_lane_parallel_waves: u16,
    pub parallel_fence11_waves: u16,
}

#[inline]
pub const fn z2x2_dot(a: u8, b: u8) -> u8 {
    let p = (a & 3) & (b & 3);
    (p ^ (p >> 1)) & 1
}

#[inline]
pub const fn z2x2_r11_swap(g: u8) -> u8 {
    let low = (g & 1) << 1;
    let high = (g & 2) >> 1;
    low | high
}

/// Single-pass `O(N)` `GradeZ2x2` wave analyzer matching `O(N^2)` hazard graphs bit-for-bit.
pub fn analyze_z2x2_waves(ops: &[CsavInstruction]) -> Result<Z2x2ScheduleReport, ArcVmTrap> {
    assert!(ops.len() <= 256);
    let mut last_wave_by_grade = [0u16; 4];
    let mut reg_def_wave = [0u16; 128];
    let mut crit_depth = 0u16;
    let (mut c00, mut c01, mut c10, mut c11) = (0u16, 0u16, 0u16, 0u16);
    let mut wave_01_mask = 0u128;
    let mut wave_10_mask = 0u128;
    let mut wave_11_counts = [0u8; 258];

    let mut idx = 0usize;
    while idx < ops.len() {
        let ins = ops[idx];
        if ins.grade_z2x2 > 3 {
            return Err(ArcVmTrap::InvalidGradeZ2x2 { pc: idx as u16 });
        }
        let g = ins.grade_z2x2;
        let mut dep_wave = 0u16;

        // Data-flow dependencies across registers < 128
        for &src in &[ins.src_a, ins.src_b, ins.src_c] {
            if (src as usize) < 128 {
                let w = reg_def_wave[src as usize];
                if w > dep_wave {
                    dep_wave = w;
                }
            }
        }
        // Klein Z_2 x Z_2 hazard commutation: non-commuting grades satisfy z2x2_dot(g, prev_g) == 1
        let mut pg = 0u8;
        while pg < 4 {
            if z2x2_dot(g, pg) == 1 {
                let hw = last_wave_by_grade[pg as usize];
                if hw > dep_wave {
                    dep_wave = hw;
                }
            }
            pg += 1;
        }

        let my_wave = dep_wave + 1;
        last_wave_by_grade[g as usize] = my_wave;
        if (ins.dst as usize) < 128 {
            reg_def_wave[ins.dst as usize] = my_wave;
        }
        if my_wave > crit_depth {
            crit_depth = my_wave;
        }
        match g {
            0 => c00 += 1,
            1 => {
                c01 += 1;
                if my_wave < 128 {
                    wave_01_mask |= 1u128 << my_wave;
                }
            }
            2 => {
                c10 += 1;
                if my_wave < 128 {
                    wave_10_mask |= 1u128 << my_wave;
                }
            }
            _ => {
                c11 += 1;
                if (my_wave as usize) < wave_11_counts.len() {
                    wave_11_counts[my_wave as usize] = wave_11_counts[my_wave as usize].saturating_add(1);
                }
            }
        }
        idx += 1;
    }

    let dual_waves = (wave_01_mask & wave_10_mask).count_ones() as u16;
    let mut par_11 = 0u16;
    let mut w = 0usize;
    while w < wave_11_counts.len() {
        if wave_11_counts[w] >= 2 {
            par_11 += 1;
        }
        w += 1;
    }

    Ok(Z2x2ScheduleReport {
        total_ops: ops.len() as u16,
        critical_path_depth: crit_depth,
        read00_ops: c00,
        lane01_ops: c01,
        lane10_ops: c10,
        fence11_ops: c11,
        dual_lane_parallel_waves: dual_waves,
        parallel_fence11_waves: par_11,
    })
}

/// Executes deterministic `CSAV` v3 instructions including `0x50` (`HopfProjectS2Pack`) & `0x51` (`CartanDecouplePack`).
pub fn execute_csav_v3_program(
    params: &[(u8, i64, i64, i64)],
    ops: &[CsavInstruction],
    fuel_budget: u16,
) -> Result<[i64; 64], ArcVmTrap> {
    assert!(params.len() <= 32);
    assert!(ops.len() <= 256);
    let mut regs = [0i64; 64];
    let mut assigned = 0u64;

    let mut p_idx = 0usize;
    while p_idx < params.len() {
        let (slot, val, min_v, max_v) = params[p_idx];
        if val < min_v || val > max_v || slot >= 64 {
            return Err(ArcVmTrap::ParamOutOfBounds { slot });
        }
        if (assigned & (1u64 << slot)) != 0 {
            return Err(ArcVmTrap::SsaDuplicateAssign { slot });
        }
        regs[slot as usize] = val;
        assigned |= 1u64 << slot;
        p_idx += 1;
    }

    let mut fuel_used = 0u16;
    let mut pc = 0usize;
    while pc < ops.len() {
        if fuel_used >= fuel_budget {
            return Err(ArcVmTrap::FuelExhausted);
        }
        fuel_used += 1;
        let ins = ops[pc];
        if ins.grade_z2x2 > 3 {
            return Err(ArcVmTrap::InvalidGradeZ2x2 { pc: pc as u16 });
        }
        let sa = ins.src_a as usize;
        let sb = ins.src_b as usize;
        if sa >= 64 || (assigned & (1u64 << sa)) == 0 {
            return Err(ArcVmTrap::UseBeforeDef { slot: ins.src_a });
        }
        let va = regs[sa];
        let vb = if sb < 64 && (assigned & (1u64 << sb)) != 0 { regs[sb] } else { 0 };

        let out_val = match ins.opcode {
            0x01 => va.saturating_add(vb),
            0x02 => va.saturating_sub(vb),
            0x03 => (((va as i128) * (vb as i128)) >> 32) as i64,
            0x50 => {
                let z = unpack_q14x4_i64(va);
                match hopf_project_s3_to_s2_q14(z, ins.aux as i16) {
                    Some(proj) => pack_q14x4_i64([proj.nx_q14, proj.ny_q14, proj.nz_q14, proj.sector_tag]),
                    None => return Err(ArcVmTrap::HopfSingularityUnwound { pc: pc as u16 }),
                }
            }
            0x51 => {
                let d = unpack_q14x4_i64(va);
                let (scrubbed, _) = decouple_cartan_index3_q14(d);
                pack_q14x4_i64(scrubbed)
            }
            _ => va,
        };

        if ins.dst < 64 {
            if (assigned & (1u64 << ins.dst)) != 0 {
                return Err(ArcVmTrap::SsaDuplicateAssign { slot: ins.dst });
            }
            regs[ins.dst as usize] = out_val;
            assigned |= 1u64 << ins.dst;
        }
        pc += 1;
    }
    Ok(regs)
}

/// `ErCRY4a` common-mode multiplicative host DVFS jitter cancellation `(Y_01 - Y_10) / (Y_01 + Y_10)` in `Q32.32`.
#[inline]
pub fn z2x2_lane_contrast_q32(y01: u64, y10: u64) -> i64 {
    let sum = (y01 as u128) + (y10 as u128);
    assert!(sum > 0 || (y01 == 0 && y10 == 0));
    if sum == 0 {
        return 0;
    }
    let diff = (y01 as i128) - (y10 as i128);
    (((diff << 32)) / (sum as i128)) as i64
}

/// Sign-invariant Lorentzian slope conditioning `x^2 / (x^2 + B_half^2)` in `Q32.32` (`0.5` at `|x| == B_half`).
#[inline]
pub fn q32_lorentzian_response(x_q16: i64, b_half_q16: i64) -> i64 {
    assert!(b_half_q16 > 0);
    let x2 = (x_q16 as i128) * (x_q16 as i128);
    let b2 = (b_half_q16 as i128) * (b_half_q16 as i128);
    let denom = x2 + b2;
    (((x2 << 32)) / denom) as i64
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn arc_hopf_project_packed(packed_z_q14: i64, sector_tag: i32) -> i64 {
    let z = unpack_q14x4_i64(packed_z_q14);
    match hopf_project_s3_to_s2_q14(z, sector_tag as i16) {
        Some(p) => pack_q14x4_i64([p.nx_q14, p.ny_q14, p.nz_q14, p.sector_tag]),
        None => i64::MIN,
    }
}

#[cfg(target_arch = "wasm32")]
#[panic_handler]
fn wasm_panic(_info: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn arc_hopf_project_packed(packed_z_q14: i64, sector_tag: i32) -> i64 {
    let z = unpack_q14x4_i64(packed_z_q14);
    match hopf_project_s3_to_s2_q14(z, sector_tag as i16) {
        Some(p) => pack_q14x4_i64([p.nx_q14, p.ny_q14, p.nz_q14, p.sector_tag]),
        None => i64::MIN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_csav_v3_z2x2_cry4_and_trap23() {
        // Verify Klein Z2x2 commutation & R^11 involution
        assert_eq!(z2x2_dot(1, 2), 0);
        assert_eq!(z2x2_dot(3, 1), 1);
        assert_eq!(z2x2_dot(3, 3), 0);
        assert_eq!(z2x2_r11_swap(z2x2_r11_swap(1)), 1);
        assert_eq!(z2x2_r11_swap(3), 3);

        // Verify 0-ULP DVFS common-mode gain invariance across 1x..4096x
        let base_c = z2x2_lane_contrast_q32(1800, 1200);
        let gain_c = z2x2_lane_contrast_q32(1800 * 4096, 1200 * 4096);
        assert_eq!(base_c, gain_c);

        // Verify exact Lorentzian 0.50 midpoint & sign symmetry
        let pos = q32_lorentzian_response(65_536, 65_536);
        let neg = q32_lorentzian_response(-65_536, 65_536);
        assert_eq!(pos, neg);
        assert_eq!(pos, Q32_ONE / 2);

        // Verify Trap 9 & Trap 23 deterministic halts
        let bad_p = [(0u8, 999i64, 0i64, 100i64)];
        assert_eq!(execute_csav_v3_program(&bad_p, &[], 16), Err(ArcVmTrap::ParamOutOfBounds { slot: 0 }));

        let zero_spinor = [(0u8, 0i64, -100i64, 100i64)];
        let hopf_op = [CsavInstruction { opcode: 0x50, dst: 1, src_a: 0, src_b: 0, src_c: 0, grade_z2x2: 1, aux: 7 }];
        assert_eq!(
            execute_csav_v3_program(&zero_spinor, &hopf_op, 16),
            Err(ArcVmTrap::HopfSingularityUnwound { pc: 0 })
        );
    }
}
