//! Ported from the C library's src/floating/common/stblchck.c: LSP stability
//! check.

use super::typedef::Float;

/// Whether the LSP vector `x` is stable: x[0] >= 0 and in ascending order.
/// An empty vector is stable.
pub fn stblchck(x: &[Float]) -> bool {
    let Some(&x0) = x.first() else {
        return true;
    };
    if x0 < 0.0 {
        return false;
    }
    let mut stbl = true;
    for k in 1..x.len() {
        if x[k] - x[k - 1] < 0.0 {
            stbl = false;
        }
    }
    stbl
}
