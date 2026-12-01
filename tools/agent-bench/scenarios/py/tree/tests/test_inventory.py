import pytest

from shopkit.inventory import Inventory, OutOfStock


def test_reserve_and_restock():
    inv = Inventory({"a": 2})
    inv.reserve("a", 2)
    with pytest.raises(OutOfStock):
        inv.reserve("a", 1)
    inv.restock("a", 5)
    assert inv.available("a") == 5
    assert inv.low() == []
