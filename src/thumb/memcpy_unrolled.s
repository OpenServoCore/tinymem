// memcpy and the __aeabi_memcpy family, unrolled. r0 dst, r1 src, r2 n.
// memcpy returns dst in r0.
//
// Pair j of the run copies byte 15 - j, so a jump to .Lmemcpy_end - 4 * n
// copies bytes n - 1 down to 0. Every pair is 4 bytes, and the .org fails the
// build if one is longer. n = 0..=16 takes one computed jump. A longer copy
// moves blocks of 16 until 1 to 16 bytes are left and then takes the jump.
// The adr needs .Lmemcpy_end on a 4-byte boundary. mov pc ignores bit 0 of
// the address, so the jump stays in Thumb state.
//
// The block loop advances r0. The __aeabi entries return nothing, so the ABI
// allows it, and memcpy saves r0 around a call. __aeabi_memcpy4 and
// __aeabi_memcpy8 copy words first, as in the byte loop build.
    .syntax unified
    .thumb
    .pushsection .text.memcpy,"ax",%progbits
    .p2align 2
    .globl __aeabi_memcpy8
    .thumb_func
    .type __aeabi_memcpy8,%function
__aeabi_memcpy8:
    .globl __aeabi_memcpy4
    .thumb_func
    .type __aeabi_memcpy4,%function
__aeabi_memcpy4:
    subs r2, r2, #4
    blo .Lmemcpy_tail
.Lmemcpy_word:
    ldmia r1!, {r3}
    stmia r0!, {r3}
    subs r2, r2, #4
    bhs .Lmemcpy_word
.Lmemcpy_tail:
    adds r2, r2, #4
    .globl __aeabi_memcpy
    .thumb_func
    .type __aeabi_memcpy,%function
__aeabi_memcpy:
.Lmemcpy_entry:
    cmp r2, #16
    bhi .Lmemcpy_blk
.Lmemcpy_small:
    lsls r2, r2, #2
    adr r3, .Lmemcpy_end
    subs r3, r3, r2
    mov pc, r3
    .p2align 2
.Lmemcpy_run:
    ldrb r3, [r1, #15]
    strb r3, [r0, #15]
    ldrb r3, [r1, #14]
    strb r3, [r0, #14]
    ldrb r3, [r1, #13]
    strb r3, [r0, #13]
    ldrb r3, [r1, #12]
    strb r3, [r0, #12]
    ldrb r3, [r1, #11]
    strb r3, [r0, #11]
    ldrb r3, [r1, #10]
    strb r3, [r0, #10]
    ldrb r3, [r1, #9]
    strb r3, [r0, #9]
    ldrb r3, [r1, #8]
    strb r3, [r0, #8]
    ldrb r3, [r1, #7]
    strb r3, [r0, #7]
    ldrb r3, [r1, #6]
    strb r3, [r0, #6]
    ldrb r3, [r1, #5]
    strb r3, [r0, #5]
    ldrb r3, [r1, #4]
    strb r3, [r0, #4]
    ldrb r3, [r1, #3]
    strb r3, [r0, #3]
    ldrb r3, [r1, #2]
    strb r3, [r0, #2]
    ldrb r3, [r1, #1]
    strb r3, [r0, #1]
    ldrb r3, [r1, #0]
    strb r3, [r0, #0]
.Lmemcpy_end:
    .org .Lmemcpy_run + 64
    bx lr

    .p2align 2
.Lmemcpy_blk:
    ldrb r3, [r1, #0]
    strb r3, [r0, #0]
    ldrb r3, [r1, #1]
    strb r3, [r0, #1]
    ldrb r3, [r1, #2]
    strb r3, [r0, #2]
    ldrb r3, [r1, #3]
    strb r3, [r0, #3]
    ldrb r3, [r1, #4]
    strb r3, [r0, #4]
    ldrb r3, [r1, #5]
    strb r3, [r0, #5]
    ldrb r3, [r1, #6]
    strb r3, [r0, #6]
    ldrb r3, [r1, #7]
    strb r3, [r0, #7]
    ldrb r3, [r1, #8]
    strb r3, [r0, #8]
    ldrb r3, [r1, #9]
    strb r3, [r0, #9]
    ldrb r3, [r1, #10]
    strb r3, [r0, #10]
    ldrb r3, [r1, #11]
    strb r3, [r0, #11]
    ldrb r3, [r1, #12]
    strb r3, [r0, #12]
    ldrb r3, [r1, #13]
    strb r3, [r0, #13]
    ldrb r3, [r1, #14]
    strb r3, [r0, #14]
    ldrb r3, [r1, #15]
    strb r3, [r0, #15]
    adds r1, r1, #16
    adds r0, r0, #16
    subs r2, r2, #16
    cmp r2, #16
    bhi .Lmemcpy_blk
    b .Lmemcpy_small

    .globl memcpy
    .thumb_func
    .type memcpy,%function
memcpy:
    push {r0, lr}
    bl .Lmemcpy_entry
    pop {r0, pc}
    .size __aeabi_memcpy8, .-__aeabi_memcpy8
    .size __aeabi_memcpy4, .-__aeabi_memcpy4
    .size __aeabi_memcpy, .-__aeabi_memcpy
    .size memcpy, .-memcpy
    .popsection
