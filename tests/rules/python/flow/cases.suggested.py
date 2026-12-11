def a(x):
    return 1
    
    

def d(x):
    if x:
        return 1
    elif x > 1:
        raise ValueError
    else:
        return 2
    

def f(x):
    while True:
        if x:
            break
    g()
    while True:
        with x:
            break
    g()
    while True:
        pass
    

def i(x):
    try:
        return 1
    except ValueError:
        pass
    j()
    for y in x:
        continue
        

def m(x):
    if x:
        return 1
    elif x > 1:
        pass
    else:
        return 2
    n()
