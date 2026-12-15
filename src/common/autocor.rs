//! Ported from the C library's src/floating/common/autocor.c: windowed
//! autocorrelation.

/// Maximum analysis window size
const WINSZ: usize = 320;

/// The autocorrelations r[0..r.len()] of `x` (as long as `window`) after
/// applying the analysis `window`
pub fn autocor(r: &mut [f64], x: &[f64], window: &[f64]) {
    let l_window = window.len();
    // Apply the analysis window
    let mut buf = [0.0; WINSZ];
    for n in 0..l_window {
        buf[n] = x[n] * window[n];
    }
    // Autocorrelation coefficients up to the lag order
    for (i, r) in r.iter_mut().enumerate() {
        let mut a0 = 0.0;
        for n in i..l_window {
            a0 += buf[n] * buf[n - i];
        }
        *r = a0;
    }
}
