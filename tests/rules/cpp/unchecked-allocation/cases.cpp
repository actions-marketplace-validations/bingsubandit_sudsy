void unchecked() {
  int *p = (int *)malloc(4);
  p[0] = 1;
//^ unchecked-allocation
  *p = 2;
// ^ unchecked-allocation
}
void checked() {
  int *p = (int *)malloc(4);
  if (!p) return;
  *p = 2;
}
void checked_other_way() {
  int *p = malloc(4);
  if (p != NULL) {
    *p = 2;
  }
}
void exits() {
  int *p = malloc(4);
  if (p == NULL) exit(1);
  *p = 2;
}
void in_condition() {
  int *p;
  if ((p = malloc(4)) == NULL) return;
  *p = 2;
}
void reassigned(int *q) {
  int *p = malloc(4);
  p = q;
  *p = 2;
}
void macro_checked() {
  int *p = malloc(4);
  TEST_ASSERT(p != NULL);
  *p = 2;
}
