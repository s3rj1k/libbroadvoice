//! Ported from the C library's src/floating/common/stblzlsp.c: LSP
//! stabilization.

use super::bvcommon::{DLSPMIN, LSPMAX, LSPMIN};
use super::typedef::Float;
use crate::ffi::slice_mut;
use core::ffi::c_int;

/// Put the LSP vector `lsp` in ascending order and impose the basic LSP
/// properties (range and minimum spacing), to avoid unstable or marginally
/// stable synthesis filters. An empty vector is left alone.
pub fn stblz_lsp(lsp: &mut [Float]) {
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
    let mut maxtmp = LSPMAX - (order - 1) as Float * DLSPMIN;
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

/// The C library's `stblz_lsp`.
///
/// # Safety
///
/// `lsp` must be valid for `order` elements.
#[unsafe(export_name = "stblz_lsp")]
pub unsafe extern "C" fn c_stblz_lsp(lsp: *mut Float, order: c_int) {
    unsafe {
        stblz_lsp(slice_mut(lsp, order));
    }
}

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
}
