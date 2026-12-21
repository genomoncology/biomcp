//! Cache admission keeps empty native pages and pages with usable identities.

use super::native_window::page_identities_admitted;

#[test]
fn cache_admits_empty_pages_and_pages_with_usable_identities() {
    for (rows, expected) in [
        (&[][..], true),
        (&[true][..], true),
        (&[false, true][..], true),
        (&[false, false][..], false),
    ] {
        assert_eq!(
            page_identities_admitted(rows, |accepted| *accepted),
            expected
        );
    }
}
