// memset, unrolled. a0 dst, a1 byte, a2 n. Returns dst in a0.
//
// The shape of the unrolled memcpy with one sb per byte. S is the size of
// one sb. It is 2 where sb has a 2-byte encoding and 4 otherwise.
    .option push
    .option norelax
    .pushsection .text.memset,"ax",@progbits
    .p2align 2
.Lmemset_run:
    sb a1, 15(a0)
    sb a1, 14(a0)
    sb a1, 13(a0)
    sb a1, 12(a0)
    sb a1, 11(a0)
    sb a1, 10(a0)
    sb a1, 9(a0)
    sb a1, 8(a0)
    sb a1, 7(a0)
    sb a1, 6(a0)
    sb a1, 5(a0)
    sb a1, 4(a0)
    sb a1, 3(a0)
    sb a1, 2(a0)
    sb a1, 1(a0)
.Lmemset_p0:
    sb a1, 0(a0)
.Lmemset_end:
    .org .Lmemset_run + 16 * (.Lmemset_end - .Lmemset_p0)
    ret

    .p2align 2
    .globl memset
    .type memset,@function
memset:
    addi a5, a2, -1
    srli a5, a5, 4
    bnez a5, .Lmemset_big
    slli a2, a2, 1
    .fill (.Lmemset_end - .Lmemset_p0 - 2) / 2, 4, 0x00c60633 // add a2, a2, a2
.Lmemset_pc:
    auipc a5, %pcrel_hi(.Lmemset_end)
    sub a5, a5, a2
    jalr zero, %pcrel_lo(.Lmemset_pc)(a5)

    .p2align 2
.Lmemset_big:
    beqz a2, .Lmemset_ret
    mv t1, ra
    andi a5, a2, 15
    slli a4, a5, 1
    .fill (.Lmemset_end - .Lmemset_p0 - 2) / 2, 4, 0x00e70733 // add a4, a4, a4
    la a3, .Lmemset_end
    sub a3, a3, a4
    jalr a3
    add a3, a0, a5
    sub a2, a2, a5
    .p2align 2
.Lmemset_blk:
    sb a1, 0(a3)
    sb a1, 1(a3)
    sb a1, 2(a3)
    sb a1, 3(a3)
    sb a1, 4(a3)
    sb a1, 5(a3)
    sb a1, 6(a3)
    sb a1, 7(a3)
    sb a1, 8(a3)
    sb a1, 9(a3)
    sb a1, 10(a3)
    sb a1, 11(a3)
    sb a1, 12(a3)
    sb a1, 13(a3)
    sb a1, 14(a3)
    sb a1, 15(a3)
    addi a3, a3, 16
    addi a2, a2, -16
    bnez a2, .Lmemset_blk
    jr t1
.Lmemset_ret:
    ret
    .size memset, .-memset
    .popsection
    .option pop
