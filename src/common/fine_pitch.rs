//! Ported from the C library's src/floating/bv16/bv16fine_pitch.c and
//! src/floating/bv32/bv32fine_pitch.c: pitch period refinement.

use super::codec::Codec;

/// Refine the coarse pitch period `cpp` on the signal `x` (LX: the
/// memory, then the frame at XOFF), searching within PITCH_DEV of it for the
/// highest normalized correlation. Return the refined pitch period and its
/// optimal single-tap predictor gain.
pub fn refinepitch<C: Codec>(x: &[f64], cpp: i32) -> (usize, f64) {
    let (frsz, xoff, minpp, maxpp) = (C::FRSZ, C::XOFF, C::MINPP, C::MAXPP);
    let x = &x[..C::LX];
    let cpp = cpp.clamp(minpp as i32, maxpp as i32 - 1) as usize;
    // The search range; MAXPP itself is never selected
    let lb = cpp.saturating_sub(C::PITCH_DEV).max(minpp);
    let ub = (cpp + C::PITCH_DEV).min(maxpp - 1);

    // Start the search from the lower bound
    let frame = &x[xoff..xoff + frsz];
    let mut cor = 0.0;
    let mut energy = 0.0;
    for (j, &f) in frame.iter().enumerate() {
        let d = x[xoff - lb + j];
        energy += d * d;
        cor += f * d;
    }
    let mut pp = lb;
    let mut cormax = cor;
    let mut cor2max = cor * cor;
    let mut energymax = energy;
    for i in lb + 1..=ub {
        let mut cor = 0.0;
        for (j, &f) in frame.iter().enumerate() {
            cor += f * x[xoff - i + j];
        }
        let cor2 = cor * cor;
        // Slide the energy window one sample back
        let (enter, leave) = (x[xoff - i], x[xoff + frsz - i]);
        energy += enter * enter - leave * leave;
        if cor2 * energymax > cor2max * energy {
            pp = i;
            cormax = cor;
            cor2max = cor2;
            energymax = energy;
        }
    }
    let ppt = if energymax != 0.0 {
        cormax / energymax
    } else {
        0.0
    };
    (pp, ppt)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bv16::consts::Bv16;
    use crate::bv32::consts::Bv32;

    fn finds_the_period_near_the_coarse_one<C: Codec>() {
        // A pulse train of period 50 with some shape
        let x: Vec<f64> = (0..C::LX)
            .map(|n| match n % 50 {
                0 => 1000.0,
                1 => -400.0,
                2 => 150.0,
                _ => 0.0,
            })
            .collect();
        let (pp, ppt) = refinepitch::<C>(&x, 49);
        assert_eq!(pp, 50);
        assert!((ppt - 1.0).abs() < 1e-9, "{ppt}");
    }

    #[test]
    fn finds_the_period_near_the_coarse_one_bv16() {
        finds_the_period_near_the_coarse_one::<Bv16>();
    }

    #[test]
    fn finds_the_period_near_the_coarse_one_bv32() {
        finds_the_period_near_the_coarse_one::<Bv32>();
    }
}
