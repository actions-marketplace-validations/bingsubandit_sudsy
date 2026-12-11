void asm_operand() {
  unsigned long flags;
  __asm__ __volatile__("mfc0 %[flags]" : [flags] "=r" (flags));
  use(flags);
}
void comma_statement() {
  int a, b;
  a = 1, b = 2;
  use(a + b);
}
void index_assignment(int *w) {
  int idx;
  int *p = &w[idx = 3];
  use(idx);
}
int macro_call() {
  int ret;
  __common_field(ret);
  FILL_ALL();
  return ret;
}
void stream_read(std::istream &in) {
  int n;
  in >> n;
  use(n);
}
void declaration_condition(int x) {
  int size;
  if (Error e = parse(x, size)) return;
  use(size);
}
int lambda_writes() {
  int result;
  run([&result](int rc) { result = rc; });
  return result;
}
void prototype_names() {
  int size;
  unsigned long (*fn)(unsigned long size);
}
