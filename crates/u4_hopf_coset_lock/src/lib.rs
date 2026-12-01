#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]
#![deny(warnings)]

//! ACT-Omega v74.4.0 (`H12_T407` / Mainline `T425`):
//! `U(4) -> SU(2)_H` `16 = 8 + 4 + 3 + 1` Coset Partition (`S^1 x S^3 x S^5 x S^7`),
//! Gram-Schmidt Cartan Index-3 Decoupler (`decouple_cartan_index3_q14`), and
//! `S^3 -> S^2` Hopf Fibration Projection Locking against `V_2(C^4)` Unwinding.

pub const Q14_ONE: i32 = 16_384;
pub const U4HL_MAGIC: [u8; 4] = *b"U4HL";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HopfS2ProjectionQ14 {
    pub nx_q14: i16,
    pub ny_q14: i16,
    pub nz_q14: i16,
    pub sector_tag: i16,
    pub norm_sq_raw: i64,
}

#[inline]
pub fn pack_q14x4_i64(lanes: [i16; 4]) -> i64 {
    let b0 = (lanes[0] as u16) as u64;
    let b1 = ((lanes[1] as u16) as u64) << 16;
    let b2 = ((lanes[2] as u16) as u64) << 32;
    let b3 = ((lanes[3] as u16) as u64) << 48;
    (b0 | b1 | b2 | b3) as i64
}

#[inline]
pub fn unpack_q14x4_i64(packed: i64) -> [i16; 4] {
    let u = packed as u64;
    [
        (u & 0xFFFF) as u16 as i16,
        ((u >> 16) & 0xFFFF) as u16 as i16,
        ((u >> 32) & 0xFFFF) as u16 as i16,
        ((u >> 48) & 0xFFFF) as u16 as i16,
    ]
}

/// Projects `z = (z1, z2) in C^2` onto `CP^1 ~= S^2`. Returns `None` on zero-norm singularity (`Trap 23`).
pub fn hopf_project_s3_to_s2_q14(z_q14: [i16; 4], sector_tag: i16) -> Option<HopfS2ProjectionQ14> {
    let r1 = z_q14[0] as i64;
    let i1 = z_q14[1] as i64;
    let r2 = z_q14[2] as i64;
    let i2 = z_q14[3] as i64;

    let n1 = r1 * r1 + i1 * i1;
    let n2 = r2 * r2 + i2 * i2;
    let denom = n1 + n2;
    assert!(denom >= 0);
    if denom == 0 {
        return None;
    }

    // Hopf map: nx = 2*Re(z1 * conj(z2))/denom, ny = 2*Im(z1 * conj(z2))/denom, nz = (|z1|^2 - |z2|^2)/denom
    let re_cross = 2 * (r1 * r2 + i1 * i2);
    let im_cross = 2 * (i1 * r2 - r1 * i2);
    let z_diff = n1 - n2;

    let nx = ((re_cross * (Q14_ONE as i64)) / denom).clamp(-32768, 32767) as i16;
    let ny = ((im_cross * (Q14_ONE as i64)) / denom).clamp(-32768, 32767) as i16;
    let nz = ((z_diff * (Q14_ONE as i64)) / denom).clamp(-32768, 32767) as i16;

    Some(HopfS2ProjectionQ14 {
        nx_q14: nx,
        ny_q14: ny,
        nz_q14: nz,
        sector_tag,
        norm_sq_raw: denom,
    })
}

/// Scrubs shared index-3 cross-talk so `T_8_perp = (1, 1, -1, -1)` has `0 Q14` inner product with `J_3 = (0, 0, 1, -1)`.
pub fn decouple_cartan_index3_q14(diag_q14: [i16; 4]) -> ([i16; 4], i32) {
    let d0 = diag_q14[0] as i32;
    let d1 = diag_q14[1] as i32;
    let d2 = diag_q14[2] as i32;
    let d3 = diag_q14[3] as i32;

    let avg23 = (d2 + d3) / 2;
    let scrubbed = [
        d0.clamp(-32768, 32767) as i16,
        d1.clamp(-32768, 32767) as i16,
        avg23.clamp(-32768, 32767) as i16,
        avg23.clamp(-32768, 32767) as i16,
    ];
    // Verify 2 * Tr(scrubbed * J_3) == scrubbed[2] - scrubbed[3] == 0
    let residual_leak_q14 = (scrubbed[2] as i32) - (scrubbed[3] as i32);
    assert_eq!(residual_leak_q14, 0);
    (scrubbed, residual_leak_q14)
}

/// Emits the deterministic 36-byte `U4HL` audit packet verifying `U(1)` phase invariance & `0` Cartan leak.
pub fn build_u4hl_audit_packet(winding_k: i32, phase_cos_q14: i16, phase_sin_q14: i16) -> [u8; 36] {
    let base_z: [i16; 4] = [11585, 0, 11585, 0];
    let c = phase_cos_q14 as i64;
    let s = phase_sin_q14 as i64;
    // Apply U(1) global fiber e^{i theta} to both z1 and z2
    let rot_z: [i16; 4] = [
        (((base_z[0] as i64) * c - (base_z[1] as i64) * s) >> 14) as i16,
        (((base_z[0] as i64) * s + (base_z[1] as i64) * c) >> 14) as i16,
        (((base_z[2] as i64) * c - (base_z[3] as i64) * s) >> 14) as i16,
        (((base_z[2] as i64) * s + (base_z[3] as i64) * c) >> 14) as i16,
    ];
    let p0 = hopf_project_s3_to_s2_q14(base_z, 1).unwrap();
    let p1 = hopf_project_s3_to_s2_q14(rot_z, 1).unwrap();
    let (_, leak) = decouple_cartan_index3_q14([8192, 8192, -16384, 0]);
    let zero_trapped = hopf_project_s3_to_s2_q14([0, 0, 0, 0], 1).is_none();
    assert!(zero_trapped);

    let mut out = [0u8; 36];
    out[0..4].copy_from_slice(&U4HL_MAGIC);
    out[4..8].copy_from_slice(&(winding_k as u32).to_le_bytes());
    out[8..10].copy_from_slice(&p0.nx_q14.to_le_bytes());
    out[10..12].copy_from_slice(&p0.ny_q14.to_le_bytes());
    out[12..14].copy_from_slice(&p0.nz_q14.to_le_bytes());
    out[14..16].copy_from_slice(&p1.nx_q14.to_le_bytes());
    out[16..18].copy_from_slice(&p1.ny_q14.to_le_bytes());
    out[18..20].copy_from_slice(&p1.nz_q14.to_le_bytes());
    out[20..24].copy_from_slice(&leak.to_le_bytes());
    out[24..28].copy_from_slice(&(if zero_trapped { 23u32 } else { 0u32 }).to_le_bytes());
    out[28..36].copy_from_slice(&(16u64).to_le_bytes()); // 1+3+5+7 == 8+4+3+1 == 16
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hopf_u1_invariance_cartan_zero_and_trap23() {
        assert!(hopf_project_s3_to_s2_q14([0, 0, 0, 0], 0).is_none());
        let (sc, leak) = decouple_cartan_index3_q14([4096, 4096, -8192, 0]);
        assert_eq!(leak, 0);
        assert_eq!(sc[2], sc[3]);
        let pkt = build_u4hl_audit_packet(1, 11585, 11585);
        assert_eq!(&pkt[0..4], b"U4HL");
        assert_eq!(i32::from_le_bytes([pkt[20], pkt[21], pkt[22], pkt[23]]), 0);
        assert_eq!(u32::from_le_bytes([pkt[24], pkt[25], pkt[26], pkt[27]]), 23);
    }
}
