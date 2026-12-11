struct S { int a; int b; };
int plain() {
  int n;
  return n;
//       ^ uninitialized-read
}
int assigned(int c) {
  int n;
  if (c) n = 1;
  return n;
}
int by_address() {
  int n;
  fill(&n);
  return n;
}
int member() {
  struct S s;
  return s.a;
//       ^ uninitialized-read
}
int member_written() {
  struct S s;
  s.a = 1;
  return s.a;
}
int loop(int k) {
  int sum;
  for (int i = 0; i < k; i++) sum += i;
//                            ^^^ uninitialized-read
  return sum;
}
int loop_init(int k) {
  int sum = 0;
  for (int i = 0; i < k; i++) sum += i;
  return sum;
}
int switched(int c) {
  int r;
  switch (c) {
    case 1: r = 1; break;
    default: r = 2; break;
  }
  return r;
}
int skipped() {
  static int n;
  extern int m;
  return n + m;
}
int class_type() {
  std::string s;
  return s.size();
}
int unevaluated() {
  int n;
  return sizeof(n);
}
int for_init(int n, int *a) { int i, j; for (i = 0, j = 0; i < n; i++) a[i] = j; return i; }
int comma_test(int n) { int c, d; for (; c = n, (d = c) < n;) n--; return d; }
