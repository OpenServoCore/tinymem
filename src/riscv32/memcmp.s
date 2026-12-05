// memcmp and bcmp, one byte loop. a0 a, a1 b, a2 n. Returns in a0 the
// difference of the first unequal pair as unsigned bytes, or 0.
    .option push
    .option norelax
    .pushsection .text.memcmp,"ax",@progbits
    .p2align .Ltinymem_align
    .globl memcmp
    .type memcmp,@function
    .globl bcmp
    .type bcmp,@function
memcmp:
bcmp:
    beqz a2, .Lmemcmp_eq
    add a2, a2, a0
    .p2align .Ltinymem_align
.Lmemcmp_loop:
    lbu a3, 0(a0)
    lbu a4, 0(a1)
    bne a3, a4, .Lmemcmp_ne
    addi a0, a0, 1
    addi a1, a1, 1
    bne a0, a2, .Lmemcmp_loop
.Lmemcmp_eq:
    li a0, 0
    ret
    .p2align .Ltinymem_align
.Lmemcmp_ne:
    sub a0, a3, a4
    ret
    .size memcmp, .-memcmp
    .size bcmp, .-bcmp
    .popsection
    .option pop
