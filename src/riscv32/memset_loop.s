// memset, byte loop. a0 dst, a1 byte, a2 n. Returns dst in a0.
    .option push
    .option norelax
    .pushsection .text.memset,"ax",@progbits
    .p2align .Ltinymem_align
    .globl memset
    .type memset,@function
memset:
    beqz a2, .Lmemset_ret
    add a2, a2, a0
    mv a3, a0
    .p2align .Ltinymem_align
.Lmemset_loop:
    sb a1, 0(a3)
    addi a3, a3, 1
    bne a3, a2, .Lmemset_loop
.Lmemset_ret:
    ret
    .size memset, .-memset
    .popsection
    .option pop
