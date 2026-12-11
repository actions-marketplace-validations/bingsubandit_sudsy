def plain(a=None):
    if a is None:
        a = []
    return a


def documented(items=None, *, extra=None):
    """Docstring."""
    if items is None:
        items = {}
    if extra is None:
        extra = set()
    return items, extra


def method(x=None):
    if x is None:
        x = list()
    pass


class A:
    def m(self, seen=None):
        if seen is None:
            seen = []
        if seen:
            return seen
        return None


def one_line(a=[]): return a


def nested(a=[1,
             2]):
    return a


def doc_only(a=None):
    """Only a docstring."""
    if a is None:
        a = []


def wrapped(a=None):
    if a is None:
        a = sorted(list())
    return a
