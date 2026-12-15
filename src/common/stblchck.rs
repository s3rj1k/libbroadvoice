//! Ported from the C library's src/floating/common/stblchck.c: LSP stability
//! check.

/// Whether the LSP vector `x` is stable: x[0] >= 0 and in ascending order.
/// An empty vector is stable.
pub fn stblchck(x: &[f64]) -> bool {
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

#[cfg(test)]
mod tests {
    // From the C library's tests/test_faults.c

    use super::*;

    #[test]
    fn rejects_bad_vectors() {
        assert!(!stblchck(&[-0.1, 0.2, 0.3]), "negative start");
        assert!(!stblchck(&[0.1, 0.3, 0.2]), "out of order");
        assert!(stblchck(&[0.1, 0.2, 0.3]));
    }
}
