// memcpy and the __aeabi_memcpy family, byte loop. r0 dst, r1 src, r2 n.
// memcpy returns dst in r0.
//
// The ABI gives __aeabi_memcpy4 and __aeabi_memcpy8 pointers that are 4-byte
// aligned, so they copy words first and leave the last 0 to 3 bytes to the
// byte loop. They advance r0, which the ABI allows since they return nothing.
// The byte loop copies bytes n - 1 down to 0 through an index and keeps r0.
    .syntax unified
    .thumb
    .pushsection .text.memcpy,"ax",%progbits
    .p2align 1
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
    .globl memcpy
    .thumb_func
    .type memcpy,%function
memcpy:
    b .Lmemcpy_next
.Lmemcpy_byte:
    ldrb r3, [r1, r2]
    strb r3, [r0, r2]
.Lmemcpy_next:
    subs r2, r2, #1
    bhs .Lmemcpy_byte
    bx lr
    .size __aeabi_memcpy8, .-__aeabi_memcpy8
    .size __aeabi_memcpy4, .-__aeabi_memcpy4
    .size __aeabi_memcpy, .-__aeabi_memcpy
    .size memcpy, .-memcpy
    .popsection
