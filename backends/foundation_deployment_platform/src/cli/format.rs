/// Format a byte count using an integer scale and fixed decimal places.
pub(super) fn scaled_bytes(bytes: u64, divisor: u64, decimals: u32) -> String {
    let scale = 10_u64.pow(decimals);
    let mut whole = bytes / divisor;
    let remainder = bytes % divisor;
    let numerator = remainder * scale;
    let mut fraction = numerator / divisor;
    let rounding_remainder = numerator % divisor;
    if rounding_remainder * 2 > divisor || (rounding_remainder * 2 == divisor && fraction % 2 == 1)
    {
        fraction += 1;
    }
    if fraction == scale {
        whole += 1;
        fraction = 0;
    }
    if decimals == 0 {
        format!("{whole}")
    } else {
        format!("{whole}.{fraction:0width$}", width = decimals as usize)
    }
}
