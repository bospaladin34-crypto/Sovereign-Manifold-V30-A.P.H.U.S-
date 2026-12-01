#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]
#![deny(warnings)]

//! ACT-Omega v74.4.0 (`H12_T402` / Mainline `T420`):
//! Closed-form `Q32.32` / `Q16.16` L2 ReLU Dissipative Lyapunov Projection
//! `f*(x) = f_hat - g * ceil(max(0, r) / ||g||_2^2)` where `r = g . f_hat + alpha * (V - c)`.
//! Guarantees discrete S-procedure residual `g . f* + alpha * (V - c) <= 0` with exact
//! identity (`0` tangential damping) inside the invariant set `r <= 0`.

pub const Q16_ONE: i64 = 1i64 << 16;
pub const Q32_ONE: i64 = 1i64 << 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DissipativeProjVerdict16 {
    pub f_star: [i64; 16],
    pub residual_before: i128,
    pub residual_after: i128,
    pub ceiling_scale_q16: i64,
    pub inside_invariant_set: bool,
    pub s_procedure_satisfied: bool,
}

#[inline]
pub fn dot16_i128(a: &[i64; 16], b: &[i64; 16]) -> i128 {
    assert_eq!(a.len(), 16);
    assert_eq!(b.len(), 16);
    let mut acc: i128 = 0;
    let mut i = 0usize;
    while i < 16 {
        acc += (a[i] as i128) * (b[i] as i128);
        i += 1;
    }
    acc
}

/// Closed-form integer ceiling projection guaranteeing `g . f* + alpha_term <= 0`.
pub fn project_relu_lyapunov_16d(
    f_hat: &[i64; 16],
    grad_v: &[i64; 16],
    alpha_times_v_minus_c: i128,
) -> DissipativeProjVerdict16 {
    let g_dot_f = dot16_i128(grad_v, f_hat);
    let g_norm_sq = dot16_i128(grad_v, grad_v);
    assert!(g_norm_sq >= 0);

    let r_before = g_dot_f + alpha_times_v_minus_c;
    if r_before <= 0 || g_norm_sq == 0 {
        return DissipativeProjVerdict16 {
            f_star: *f_hat,
            residual_before: r_before,
            residual_after: r_before,
            ceiling_scale_q16: 0,
            inside_invariant_set: r_before <= 0,
            s_procedure_satisfied: r_before <= 0,
        };
    }

    // Ceiling integer quotient q = ceil(r_before / g_norm_sq) = (r_before + g_norm_sq - 1) / g_norm_sq
    let q_ceil = (r_before + g_norm_sq - 1) / g_norm_sq;
    assert!(q_ceil * g_norm_sq >= r_before);

    let mut f_star = [0i64; 16];
    let mut i = 0usize;
    while i < 16 {
        let corr = (grad_v[i] as i128) * q_ceil;
        f_star[i] = ((f_hat[i] as i128) - corr).clamp(i64::MIN as i128, i64::MAX as i128) as i64;
        i += 1;
    }

    let r_after = dot16_i128(grad_v, &f_star) + alpha_times_v_minus_c;
    let scale_q16 = ((r_before << 16) / g_norm_sq).clamp(0, i64::MAX as i128) as i64;

    DissipativeProjVerdict16 {
        f_star,
        residual_before: r_before,
        residual_after: r_after,
        ceiling_scale_q16: scale_q16,
        inside_invariant_set: false,
        s_procedure_satisfied: r_after <= 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inside_identity_and_outside_s_procedure() {
        let f_in = [120, -45, 30, 12, -9, 4, 88, -11, 7, 19, -3, 5, 14, -22, 6, 1];
        let g = [2, 1, 1, 0, -1, 1, 2, 0, 1, 1, 0, 1, -1, 1, 0, 1];
        let v_in = project_relu_lyapunov_16d(&f_in, &g, -5_000);
        assert!(v_in.inside_invariant_set);
        assert!(v_in.s_procedure_satisfied);
        assert_eq!(v_in.f_star, f_in);

        let v_out = project_relu_lyapunov_16d(&f_in, &g, 25_000);
        assert!(!v_out.inside_invariant_set);
        assert!(v_out.residual_before > 0);
        assert!(v_out.residual_after <= 0);
        assert!(v_out.s_procedure_satisfied);
    }
}
