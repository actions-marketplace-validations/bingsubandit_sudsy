from shopkit.pricing import apply_coupon, bulk_discount, split_evenly, with_tax


def test_tax_and_discounts():
    assert with_tax(1000) == 1200
    assert bulk_discount(10, 1000) == 900
    assert bulk_discount(2, 1000) == 1000
    assert apply_coupon(1000, "HALF") == 500
    assert apply_coupon(1000, "NOPE") == 1000


def test_split_evenly_keeps_the_total():
    assert split_evenly(10, 3) == [4, 3, 3]
