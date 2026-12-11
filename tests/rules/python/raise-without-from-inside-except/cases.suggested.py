x = 1
try:
    pass
except OSError as e:
    if x:
        raise ValueError("nested")
    try:
        raise ValueError("try body")
    except KeyError:
        raise ValueError("inner handler")
    
    
    

    def g():
        raise ValueError("function")


try:
    pass
except* OSError:
    raise ValueError
