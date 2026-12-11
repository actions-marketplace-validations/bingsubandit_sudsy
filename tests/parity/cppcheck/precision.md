# cppcheck leg: precision of Sudsy's findings

Sample: every finding of a rule mapped to a cppcheck check on the corpus (14 of `shift-overflow`; no other rule is mapped yet, so the sample is below the 100 the leg asks for). Judged by reading the line: each is a literal `1 << 31` or `1LL << 63`, a signed shift into the sign bit (undefined behaviour in C and before C++20): 14 true, 0 false (100%). cppcheck reports 12 of them; the two it does not (`smp-bmips.c:92`, `intel.c:838`) are the same construct.

- cpp/linux/arch/arm64/kernel/probes/simulate-insn.c:56
- cpp/linux/arch/arm64/kernel/probes/simulate-insn.c:64
- cpp/linux/arch/arm64/kernel/probes/simulate-insn.c:71
- cpp/linux/arch/arm64/kernel/probes/simulate-insn.c:79
- cpp/linux/arch/arm64/kernel/probes/simulate-insn.c:111
- cpp/linux/arch/mips/kernel/smp-bmips.c:92
- cpp/linux/arch/mips/kernel/smp-bmips.c:627
- cpp/linux/arch/mips/kernel/traps.c:1846
- cpp/linux/arch/mips/kernel/traps.c:1901
- cpp/linux/arch/sh/kernel/cpu/sh2a/fpu.c:534
- cpp/linux/arch/sh/kernel/cpu/sh4a/clock-sh7724.c:132
- cpp/linux/arch/x86/kernel/cpu/cacheinfo.c:811
- cpp/linux/arch/x86/kernel/cpu/intel.c:838
- cpp/linux/tools/testing/selftests/kvm/lib/test_util.c:34

## Value-flow rules (only `unchecked-allocation` is in the preset; the other two are below the bar and `planned`; judged by reading the enclosing function; every finding, all samples are below 50)

- `unchecked-allocation`: 20 findings, 20 true (100%): each dereferences a `malloc`/`calloc` result that nothing checks (`ynl.c`, `exec-cmd.c`, `kvm_util.c`, `lsmtest_main.c`). cppcheck reports 9 of them as `nullPointerOutOfMemory`.
- With the macro expander (first 50 of each): `null-dereference` 0 of 50 true (141 findings: `KCSAN_TEST_REQUIRES` in `kcsan_test.c` skips the test through `kunit_skip`, defined outside the file); `uninitialized-read` 0 of 7; `unchecked-allocation` 17 of 50 before an unknown macro statement made its named locals unknown (33 false after `TEST_ASSERT(p != NULL)` in `kvm_util.c`), 20 of 20 after.
- `null-dereference`, before the expander: 4 findings, 1 true (25%): `kunit-test.c:119`, a literal `NULL` store. The false ones are a prototype parameter name (`test1.c:4400`) and a loop-carried assignment (`amd_gart_64.c:414`, listed twice).
- `uninitialized-read`: 3 findings, 0 true: two arrays that decay without a read (`kcpustat.cpustat`) and `__user` in a cast. The rule reports almost nothing on this corpus because every cppcheck `uninitvar` here is a macro-loop cursor (`list_for_each_entry(p, ...)`) cppcheck cannot see through; the engine treats the macro as assigning its arguments.
