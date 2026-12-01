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
