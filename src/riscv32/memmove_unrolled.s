// memmove next to the unrolled memcpy. a0 dst, a1 src, a2 n. Returns dst
// in a0. The unrolled memcpy does not copy in address order, so it gets
// only regions that do not overlap, where dst - src and src - dst, taken
// unsigned, are both at least n. Overlapping regions take a byte loop in
// the direction that reads each byte before it is overwritten.
    .option push
    .option norelax
    .pushsection .text.memmove,"ax",@progbits
    .p2align 2
    .globl memmove
    .type memmove,@function
memmove:
    sub a5, a0, a1
    bltu a5, a2, .Lmemmove_back
    neg a5, a5
    bltu a5, a2, .Lmemmove_fwd
    j memcpy
    .p2align 2
.Lmemmove_fwd:
    add a2, a2, a1
    mv a3, a0
    .p2align 2
.Lmemmove_floop:
    lbu a4, 0(a1)
    addi a1, a1, 1
    sb a4, 0(a3)
    addi a3, a3, 1
    bne a1, a2, .Lmemmove_floop
    ret
    .p2align 2
.Lmemmove_back:
    add a1, a1, a2
    add a3, a0, a2
    .p2align 2
.Lmemmove_bloop:
    addi a1, a1, -1
    addi a3, a3, -1
    lbu a4, 0(a1)
    sb a4, 0(a3)
    bne a3, a0, .Lmemmove_bloop
    ret
    .size memmove, .-memmove
    .popsection
    .option pop
