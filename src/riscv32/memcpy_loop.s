// memcpy, byte loop. a0 dst, a1 src, a2 n. Returns dst in a0.
    .option push
    .option norelax
    .pushsection .text.memcpy,"ax",@progbits
    .p2align .Ltinymem_align
    .globl memcpy
    .type memcpy,@function
memcpy:
    beqz a2, .Lmemcpy_ret
    add a2, a2, a1
    mv a3, a0
    .p2align .Ltinymem_align
.Lmemcpy_loop:
    lbu a4, 0(a1)
    addi a1, a1, 1
    sb a4, 0(a3)
    addi a3, a3, 1
    bne a1, a2, .Lmemcpy_loop
.Lmemcpy_ret:
    ret
    .size memcpy, .-memcpy
    .popsection
    .option pop
