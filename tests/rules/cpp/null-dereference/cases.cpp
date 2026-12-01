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
#define SET_TYPE(r, t) ((r)->type = (t))
#define SET_BOTH(r, t) SET_TYPE(r, t); SET_TYPE(r, 0)
void macro_expanded() {
  struct S *r = NULL;
  SET_BOTH(r, 1);
//^^^^^^^^ null-dereference
}
void macro_checked_arg(struct S *q) {
  struct S *r = q;
  SET_TYPE(r, 1);
}
void macro_group() {
#ifdef FAST
  struct S *r = &cur;
#else
  struct S *r = NULL;
#endif
  SET_TYPE(r, 2);
//^^^^^^^^ null-dereference
}
#define ZERO_TYPE(r) do { (r)->type = 0; } while (0)
void macro_do_while() {
  struct S *r = NULL;
  ZERO_TYPE(r);
//^^^^^^^^^ null-dereference
}
