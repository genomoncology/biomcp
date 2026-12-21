//! The partition files DDInter publishes, listed once for the download and the conversion.
macro_rules! published {
    ($($code:literal),* $(,)?) => {
        /// Every partition DDInter publishes (checked 2026-11-13): its code and its path on
        /// DDInter's site.
        pub(super) const PART_PATHS: &[(&str, &str)] = &[$((
            $code,
            concat!("/static/media/download/ddinter_downloads_code_", $code, ".csv"),
        )),*];
        /// The same partitions as one complete download set, in the same order.
        #[cfg(feature = "fetch")]
        pub(super) const PARTS: &[biomcp_fetch::BundlePart] = &[$(biomcp_fetch::BundlePart {
            format: None,
            name: $code,
            path: concat!("/static/media/download/ddinter_downloads_code_", $code, ".csv"),
        }),*];
    };
}
published!(
    "A", "B", "C", "D", "G", "H", "J", "L", "M", "N", "P", "R", "S", "U", "V",
);
