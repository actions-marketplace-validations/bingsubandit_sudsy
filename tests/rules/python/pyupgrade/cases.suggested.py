import select
import socket

Base = M = f = 1


class A(object):
    pass


class B(Base, object, metaclass=M):
    pass


x = u"a" "b"
y = f(u"a", "b")

try:
    pass
except IOError:
    pass
except (EnvironmentError, ValueError, socket.error):
    pass
except select.error:
    pass
raise IOError("x")

