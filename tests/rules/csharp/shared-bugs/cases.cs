class A
{
    int T;
    void F(int a, bool b)
    {
        if (a == a) { }
//          ^^^^^^ no-self-compare
//                  ^^^ no-empty-block
        if (true) { b = !b; }
//          ^^^^ no-constant-condition
        while (b = a > 1) { b = false; }
//             ^^^^^^^^^ no-assignment-in-condition
        switch (a) { case 1: break; case 1: break; }
//                                  ^^^^^^^^^^^^^^ no-duplicate-case
        try { b = true; } catch { }
//                        ^^^^^^^^^ no-empty-catch
        var c = 1 == 2;
//              ^^^^^^ no-constant-comparison
        a = a;
//          ^ no-self-assign
        var d = new A { T = T };
        var e = a switch { 1 => 1, _ when b => 2, _ when !b => 3, _ => 0 };
        var f = a switch { 1 => 1, _ when b => 2, _ when b => 3, _ => 0 };
//                                                ^^^^^^^^^^^^^ no-duplicate-case
    }
}
