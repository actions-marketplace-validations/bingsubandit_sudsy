void direct() {
  int *p = nullptr;
  *p = 1;
// ^ null-dereference
}
void assigned(int *q) {
  int *p = q;
  *p = 1;
}
void checked_null(int *q) {
  int *p = q;
  if (!p) {
    p->x = 1;
//  ^ null-dereference
  }
}
void checked_nonnull(int *q) {
  int *p = q;
  if (p == NULL) return;
  p->x = 1;
}
void maybe(int c) {
  int *p = 0;
  if (c) p = &c;
  *p = 1;
}
void after_macro_loop(int n) {
  int *p = 0;
  each_item(n) { p = &n; break; }
  if (p) *p = 1;
}
