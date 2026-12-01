from shopkit.cart import Cart


def test_add_merges_lines_and_totals():
    cart = Cart()
    cart.add("a", 250)
    cart.add("a", 250, 2)
    cart.add("b", 100)
    assert cart.skus() == ["a", "b"]
    assert cart.total() == 850


def test_remove():
    cart = Cart()
    cart.add("a", 250)
    cart.remove("a")
    assert cart.total() == 0
