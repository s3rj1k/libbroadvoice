//! Ported from the C library's src/floating/bv16/bv16ptquan.c and
//! src/floating/bv32/bv32ptquan.c: pitch tap quantization, and
//! bv16ptdec.c and bv32ptdec.c: its decoding.

use super::codec::Codec;

/// Quantize the 3-tap pitch predictor of the frame of `x` (LX: the memory,
/// then the frame at XOFF) at pitch period `pp` (MINPP to MAXPP - 1) with
/// the pitch tap codebook, which holds for each entry the 9 terms of the
/// prediction gain; `b` gets the 3 taps of the best entry. Return the
/// codebook index.
pub fn pitchtapquan<C: Codec>(x: &[f64], pp: usize, b: &mut [f64]) -> usize {
    let (frsz, xoff) = (C::FRSZ, C::XOFF);
    let x = &x[..C::LX];
    let frame = &x[xoff..xoff + frsz];
    // The correlations of the frame with the signal one pitch period earlier
    // (taps at pp - 1, pp and pp + 1), then the energies and cross terms of
    // those 3 delayed signals
    let mut p = [0.0; 9];
    for (i, p) in p.iter_mut().take(3).enumerate() {
        let d = xoff + 1 - pp - i;
        let mut t = 0.0;
        for (j, &f) in frame.iter().enumerate() {
            t += f * x[d + j];
        }
        *p = t;
    }
    let k0 = xoff - pp - 1;
    let (s0, s1, s2) = (x[k0], x[k0 + 1], x[k0 + 2]);
    let t0 = s0 * s0;
    let t1 = s0 * s1;
    p[8] = t0;
    p[4] = t1;
    p[5] = s0 * s2;
    let (s0, s1, s2) = (x[k0 + 1], x[k0 + 2], x[k0 + 3]);
    let t2 = s0 * s0;
    p[8] += t2;
    p[4] += s0 * s1;
    p[5] += s0 * s2;
    for k in k0 + 2..k0 + frsz {
        let (s0, s1, s2) = (x[k], x[k + 1], x[k + 2]);
        p[8] += s0 * s0;
        p[4] += s0 * s1;
        p[5] += s0 * s2;
    }
    let (s0, s1) = (x[k0 + frsz], x[k0 + frsz + 1]);
    p[7] = p[8] + s0 * s0 - t0;
    p[3] = p[4] + s0 * s1 - t1;
    p[6] = p[7] + s1 * s1 - t2;

    // The codebook entry with the highest prediction gain
    let mut cormax = -1.0e30;
    let mut qidx = 0;
    for (i, cb) in C::PP9CB.chunks_exact(9).take(C::PPCBSZ).enumerate() {
        let mut cor = 0.0;
        for (&c, &p) in cb.iter().zip(&p) {
            cor += c * p;
        }
        if cor > cormax {
            cormax = cor;
            qidx = i;
        }
    }
    pp3dec::<C>(qidx, b);
    qidx
}

/// The energy of the prediction error of the frame of `x` (as for
/// [`pitchtapquan`]) with the 3 pitch predictor taps `b` at pitch period
/// `pp` (BV16 only: its gain quantization works on it)
pub fn pitch_error_energy<C: Codec>(x: &[f64], pp: usize, b: &[f64]) -> f64 {
    let (frsz, xoff) = (C::FRSZ, C::XOFF);
    let x = &x[..C::LX];
    let mut t = 0.0;
    for (i, &f) in x[xoff..xoff + frsz].iter().enumerate() {
        let d = xoff + 1 - pp + i;
        let t0 = f - b[0] * x[d] - b[1] * x[d - 1] - b[2] * x[d - 2];
        t += t0 * t0;
    }
    t
}

/// The 3 pitch predictor taps `b` of the pitch tap codebook entry `idx`
pub fn pp3dec<C: Codec>(idx: usize, b: &mut [f64]) {
    let fp = &C::PP9CB[idx * 9..];
    for i in 0..3 {
        b[i] = fp[i] * 0.5;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bv16::consts::Bv16;
    use crate::bv32::consts::Bv32;

    fn taps_of_a_periodic_signal<C: Codec>() {
        let x: Vec<f64> = (0..C::LX)
            .map(|n| ((n % 37) as f64 - 18.0) * 100.0)
            .collect();
        let mut b = [0.0; 3];
        let q = pitchtapquan::<C>(&x, 37, &mut b);
        let re = pitch_error_energy::<C>(&x, 37, &b);
        let energy: f64 = x[C::XOFF..].iter().map(|v| v * v).sum();
        assert!(re < 0.1 * energy, "error {re} of {energy}");
        // The chosen entry's taps are the codebook's, halved
        for (i, &b) in b.iter().enumerate() {
            assert_eq!(b, C::PP9CB[q * 9 + i] * 0.5);
        }
        // Most of the weight is on the middle tap, at the period
        assert!(
            b[1] > 0.5 && b[0].abs() < b[1] && b[2].abs() < b[1],
            "{b:?}"
        );
    }

    #[test]
    fn taps_of_a_periodic_signal_bv16() {
        taps_of_a_periodic_signal::<Bv16>();
    }

    #[test]
    fn taps_of_a_periodic_signal_bv32() {
        taps_of_a_periodic_signal::<Bv32>();
    }
}
