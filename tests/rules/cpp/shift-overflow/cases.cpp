int a = 1 << 31;
//      ^^^^^^^ shift-overflow
int b = 1U << 31;
int c = 1 << 30;
long d = 1LL << 63;
//       ^^^^^^^^^ shift-overflow
long e = 1UL << 63;
long f = 1L << 40;
