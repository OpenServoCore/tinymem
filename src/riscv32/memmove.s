// memmove next to the byte-loop memcpy. a0 dst, a1 src, a2 n. Returns dst
// in a0. The byte-loop memcpy copies upwards, which is safe whenever
// dst - src, taken unsigned, is at least n.
    .option push
    .option norelax
    .pushsection .text.memmove,"ax",@progbits
    .p2align .Ltinymem_align
    .globl memmove
    .type memmove,@function
memmove:
    sub a5, a0, a1
    bltu a5, a2, .Lmemmove_back
    j memcpy
    .p2align .Ltinymem_align
.Lmemmove_back:
    add a1, a1, a2
    add a3, a0, a2
    .p2align .Ltinymem_align
.Lmemmove_loop:
    addi a1, a1, -1
    addi a3, a3, -1
    lbu a4, 0(a1)
    sb a4, 0(a3)
    bne a3, a0, .Lmemmove_loop
    ret
    .size memmove, .-memmove
    .popsection
    .option pop
