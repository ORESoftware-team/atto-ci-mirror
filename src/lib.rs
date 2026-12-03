//! Bitcoin testnet fee arithmetic. Simulation-only domain primitives.
#![forbid(unsafe_code)]

/// Calculates a fee from an integer satoshi-per-vbyte quote.
pub fn fee_sats(vbytes: u64, sats_per_vbyte: u64) -> Option<u64> {
    if vbytes == 0 || sats_per_vbyte == 0 {
        return None;
    }
    vbytes.checked_mul(sats_per_vbyte)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_or_overflowing_fee_is_rejected() {
        assert_eq!(fee_sats(0, 1), None);
        assert_eq!(fee_sats(1, 0), None);
        assert_eq!(fee_sats(u64::MAX, 2), None);
        assert_eq!(fee_sats(200, 5), Some(1000));
    }
}
