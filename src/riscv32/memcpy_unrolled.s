// memcpy, unrolled. a0 dst, a1 src, a2 n. Returns dst in a0.
//
// Pair j of the run copies byte 15 - j, so a jump to .Lmemcpy_end - n * S
// copies bytes n - 1 down to 0. S is the size of one lbu / sb pair. It is 4
// where both have 2-byte encodings and 8 otherwise. S is read off the last
// pair, which has offset 0 and so no encoding makes it longer than the others.
// The .org fails the build if any pair is longer. The slli scales n by 4,
// and the .fill adds one doubling when S is 8.
// n = 1..=16 takes one computed jump. n = 0 returns at once. n > 16 copies
// the n mod 16 head through the same run as a call, then blocks of 16.
    .option push
    .option norelax
    .pushsection .text.memcpy,"ax",@progbits
    .p2align 2
.Lmemcpy_run:
    lbu a4, 15(a1)
    sb a4, 15(a0)
    lbu a4, 14(a1)
    sb a4, 14(a0)
    lbu a4, 13(a1)
    sb a4, 13(a0)
    lbu a4, 12(a1)
    sb a4, 12(a0)
    lbu a4, 11(a1)
    sb a4, 11(a0)
    lbu a4, 10(a1)
    sb a4, 10(a0)
    lbu a4, 9(a1)
    sb a4, 9(a0)
    lbu a4, 8(a1)
    sb a4, 8(a0)
    lbu a4, 7(a1)
    sb a4, 7(a0)
    lbu a4, 6(a1)
    sb a4, 6(a0)
    lbu a4, 5(a1)
    sb a4, 5(a0)
    lbu a4, 4(a1)
    sb a4, 4(a0)
    lbu a4, 3(a1)
    sb a4, 3(a0)
    lbu a4, 2(a1)
    sb a4, 2(a0)
    lbu a4, 1(a1)
    sb a4, 1(a0)
.Lmemcpy_p0:
    lbu a4, 0(a1)
    sb a4, 0(a0)
.Lmemcpy_end:
    .org .Lmemcpy_run + 16 * (.Lmemcpy_end - .Lmemcpy_p0)
    ret

    .p2align 2
    .globl memcpy
    .type memcpy,@function
memcpy:
    addi a5, a2, -1
    srli a5, a5, 4
    bnez a5, .Lmemcpy_big
    slli a2, a2, 2
    .fill (.Lmemcpy_end - .Lmemcpy_p0 - 4) / 4, 4, 0x00c60633 // add a2, a2, a2
.Lmemcpy_pc:
    auipc a5, %pcrel_hi(.Lmemcpy_end)
    sub a5, a5, a2
    jalr zero, %pcrel_lo(.Lmemcpy_pc)(a5)

    .p2align 2
.Lmemcpy_big:
    beqz a2, .Lmemcpy_ret
    mv t1, ra
    andi a5, a2, 15
    slli a4, a5, 2
    .fill (.Lmemcpy_end - .Lmemcpy_p0 - 4) / 4, 4, 0x00e70733 // add a4, a4, a4
    la a3, .Lmemcpy_end
    sub a3, a3, a4
    jalr a3
    add a1, a1, a5
    add a3, a0, a5
    sub a2, a2, a5
    .p2align 2
.Lmemcpy_blk:
    lbu a4, 0(a1)
    sb a4, 0(a3)
    lbu a4, 1(a1)
    sb a4, 1(a3)
    lbu a4, 2(a1)
    sb a4, 2(a3)
    lbu a4, 3(a1)
    sb a4, 3(a3)
    lbu a4, 4(a1)
    sb a4, 4(a3)
    lbu a4, 5(a1)
    sb a4, 5(a3)
    lbu a4, 6(a1)
    sb a4, 6(a3)
    lbu a4, 7(a1)
    sb a4, 7(a3)
    lbu a4, 8(a1)
    sb a4, 8(a3)
    lbu a4, 9(a1)
    sb a4, 9(a3)
    lbu a4, 10(a1)
    sb a4, 10(a3)
    lbu a4, 11(a1)
    sb a4, 11(a3)
    lbu a4, 12(a1)
    sb a4, 12(a3)
    lbu a4, 13(a1)
    sb a4, 13(a3)
    lbu a4, 14(a1)
    sb a4, 14(a3)
    lbu a4, 15(a1)
    sb a4, 15(a3)
    addi a1, a1, 16
    addi a3, a3, 16
    addi a2, a2, -16
    bnez a2, .Lmemcpy_blk
    jr t1
.Lmemcpy_ret:
    ret
    .size memcpy, .-memcpy
    .popsection
    .option pop
