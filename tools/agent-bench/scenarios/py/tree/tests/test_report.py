from shopkit.cart import Cart
from shopkit.report import money, receipt, summary


def test_money_and_receipt():
    cart = Cart()
    cart.add("tea", 450, 2)
    assert money(905) == "9.05"
    assert receipt(cart).splitlines()[-1].endswith("9.00")
    assert summary(cart) == {"lines": 1, "total": 900}
