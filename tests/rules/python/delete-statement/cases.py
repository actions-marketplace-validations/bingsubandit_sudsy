def f(a):
    breakpoint()
#   ^^^^^^^^^^^^ no-debugger
    a = a
#       ^ no-self-assign
    g(a)
#   ^ undefined-variable


def h(a):
    breakpoint()
#   ^^^^^^^^^^^^ no-debugger


x = breakpoint()
#   ^^^^^^^^^^^^ no-debugger
