//! Ported from the C library's src/floating/common/stblzlsp.c: LSP
//! stabilization.

use super::consts::{DLSPMIN, LSPMAX, LSPMIN};

/// Put the LSP vector `lsp` in ascending order and impose the basic LSP
/// properties (range and minimum spacing), to avoid unstable or marginally
/// stable synthesis filters. An empty vector is left alone.
pub fn stblz_lsp(lsp: &mut [f64]) {
    let order = lsp.len();
    if order == 0 {
        return;
    }
    // Order the LSPs, the minimum stability requirement
    loop {
        let mut reversed = false;
        for i in 0..order - 1 {
            if lsp[i] > lsp[i + 1] {
                lsp.swap(i, i + 1);
                reversed = true;
            }
        }
        if !reversed {
            break;
        }
    }
    // Impose the basic LSP properties
    let mut maxtmp = LSPMAX - (order - 1) as f64 * DLSPMIN;
    if lsp[0] < LSPMIN {
        lsp[0] = LSPMIN;
    } else if lsp[0] > maxtmp {
        lsp[0] = maxtmp;
    }
    for i in 0..order - 1 {
        // Lower and upper bound for lsp[i + 1]
        let mintmp = lsp[i] + DLSPMIN;
        maxtmp += DLSPMIN;
        // Minimum spacing to lsp[i]; the remaining LSPs must fit in the
        // remaining space
        if lsp[i + 1] < mintmp {
            lsp[i + 1] = mintmp;
        } else if lsp[i + 1] > maxtmp {
            lsp[i + 1] = maxtmp;
        }
    }
}

// ---- C ABI -----------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::super::stblchck::stblchck;
    use super::*;

    #[test]
    fn orders_and_spaces() {
        let mut lsp = [0.5, 0.1, 0.1, -0.2, 1.5, 0.3, 0.31, 0.9];
        assert!(!stblchck(&lsp));
        stblz_lsp(&mut lsp);
        assert!(stblchck(&lsp));
        assert!(lsp[0] >= LSPMIN);
        for k in 1..lsp.len() {
            assert!(lsp[k] - lsp[k - 1] >= DLSPMIN - 1e-12, "{lsp:?}");
        }
        assert!(lsp[lsp.len() - 1] <= LSPMAX + 1e-12);
    }

    // From the C library's tests/test_faults.c

    use crate::common::consts::{DLSPMIN, LPCO, LSPMAX, LSPMIN};

    fn check_lsp_valid(lsp: &[f64; LPCO]) {
        assert!(
            lsp[0] >= LSPMIN - 1e-12,
            "lsp[0] = {} below the minimum",
            lsp[0]
        );
        assert!(
            lsp[LPCO - 1] <= LSPMAX + 1e-12,
            "lsp[{}] = {} above the maximum",
            LPCO - 1,
            lsp[LPCO - 1]
        );
        for i in 1..LPCO {
            assert!(
                lsp[i] - lsp[i - 1] >= DLSPMIN - 1e-12,
                "lsp[{}]/lsp[{i}] spacing too small",
                i - 1
            );
        }
    }

    #[test]
    fn all_near_nyquist() {
        let mut lsp = [0.999; LPCO];
        stblz_lsp(&mut lsp);
        check_lsp_valid(&lsp);
    }

    #[test]
    fn all_near_zero() {
        let mut lsp = [0.0; LPCO];
        stblz_lsp(&mut lsp);
        check_lsp_valid(&lsp);
    }

    #[test]
    fn reversed() {
        let mut lsp: [f64; LPCO] = core::array::from_fn(|i| 0.9 - 0.1 * i as f64);
        stblz_lsp(&mut lsp);
        check_lsp_valid(&lsp);
    }
}
