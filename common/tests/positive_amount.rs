use common::{require_all_positive, require_positive_amount, NonPositiveAmountError};

#[test]
fn rejects_zero_negative_and_min_table() {
    let cases: &[(i128, bool)] = &[
        (i128::MIN, false),
        (-1_000_000, false),
        (-1, false),
        (0, false),
        (1, true),
        (1_000_000, true),
        (i128::MAX, true),
    ];
    for (amount, ok) in cases {
        let got = require_positive_amount(*amount);
        if *ok {
            assert_eq!(got, Ok(*amount), "amount {amount} should be accepted");
        } else {
            assert_eq!(
                got,
                Err(NonPositiveAmountError),
                "amount {amount} should be rejected"
            );
        }
    }
}

#[test]
fn batch_rejects_when_any_element_invalid() {
    assert_eq!(require_all_positive(&[1, 2, 3]), Ok(()));
    assert_eq!(
        require_all_positive(&[1, 0, 3]),
        Err(NonPositiveAmountError)
    );
    assert_eq!(
        require_all_positive(&[1, -5, 3]),
        Err(NonPositiveAmountError)
    );
    assert_eq!(
        require_all_positive(&[1, i128::MIN]),
        Err(NonPositiveAmountError)
    );
    assert_eq!(require_all_positive(&[]), Ok(()));
}
