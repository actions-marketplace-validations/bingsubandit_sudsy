from shopkit.pricing import round_to_5


def test_round_to_5():
    assert [round_to_5(c) for c in (1000, 1002, 1003, 1007, 1008)] == [1000, 1000, 1005, 1005, 1010]
