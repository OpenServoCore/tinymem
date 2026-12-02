// memmove and the __aeabi_memmove family, next to the byte-loop memcpy.
// r0 dst, r1 src, r2 n. memmove returns dst in r0.
//
// A copy from the last byte down is safe unless dst is below src and the
// regions overlap, which is when src - dst, taken unsigned, is less than n.
// That case copies from the first byte up. Both loops are in this routine, so
// it does not need memcpy.
    .syntax unified
    .thumb
    .pushsection .text.memmove,"ax",%progbits
    .p2align 1
    .globl __aeabi_memmove8
    .thumb_func
    .type __aeabi_memmove8,%function
__aeabi_memmove8:
    .globl __aeabi_memmove4
    .thumb_func
    .type __aeabi_memmove4,%function
__aeabi_memmove4:
    .globl __aeabi_memmove
    .thumb_func
    .type __aeabi_memmove,%function
__aeabi_memmove:
    .globl memmove
    .thumb_func
    .type memmove,%function
memmove:
    subs r3, r1, r0
    cmp r3, r2
    blo .Lmemmove_up
    b .Lmemmove_dnext
.Lmemmove_down:
    ldrb r3, [r1, r2]
    strb r3, [r0, r2]
.Lmemmove_dnext:
    subs r2, r2, #1
    bhs .Lmemmove_down
    bx lr
.Lmemmove_up:
    mov r12, r0
    adds r0, r0, r2
    adds r1, r1, r2
    rsbs r2, r2, #0
.Lmemmove_uloop:
    ldrb r3, [r1, r2]
    strb r3, [r0, r2]
    adds r2, r2, #1
    bne .Lmemmove_uloop
    mov r0, r12
    bx lr
    .size __aeabi_memmove8, .-__aeabi_memmove8
    .size __aeabi_memmove4, .-__aeabi_memmove4
    .size __aeabi_memmove, .-__aeabi_memmove
    .size memmove, .-memmove
    .popsection
