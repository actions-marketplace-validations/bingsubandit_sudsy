def plain(a=[]):
#           ^^ mutable-argument-default
    return a


def documented(items={}, *, extra=set()):
#                    ^^ mutable-argument-default
#                                 ^^^^^ function-call-in-default
#                                 ^^^^^ mutable-argument-default
    """Docstring."""
    return items, extra


def method(x=list()):
#            ^^^^^^ function-call-in-default
#            ^^^^^^ mutable-argument-default
    pass


class A:
    def m(self, seen=[]):
#                    ^^ mutable-argument-default
        if seen:
            return seen
        return None


def one_line(a=[]): return a
#              ^^ mutable-argument-default


def nested(a=[1,
#            ^ mutable-argument-default
             2]):
    return a


def doc_only(a=[]):
#              ^^ mutable-argument-default
    """Only a docstring."""


def wrapped(a=sorted(list())):
#             ^^^^^^^^^^^^^^ function-call-in-default
#                    ^^^^^^ function-call-in-default
    return a
