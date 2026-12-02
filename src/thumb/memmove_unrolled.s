// memmove and the __aeabi_memmove family, next to the unrolled memcpy.
// r0 dst, r1 src, r2 n. memmove returns dst in r0.
//
// The unrolled memcpy does not copy in address order, so it gets only regions
// that do not overlap, where dst - src and src - dst, taken unsigned, are
// both at least n. Overlapping regions take a byte loop in the direction that
// reads each byte before it is overwritten. The jump to __aeabi_memcpy loads
// the address from a literal, since a Thumb branch to another section reaches
// only 2 KiB. The __aeabi entries return nothing and may change r0. memmove
// saves r0 around a call.
    .syntax unified
    .thumb
    .pushsection .text.memmove,"ax",%progbits
    .p2align 2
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
.Lmemmove_entry:
    subs r3, r0, r1
    cmp r3, r2
    blo .Lmemmove_down
    rsbs r3, r3, #0
    cmp r3, r2
    blo .Lmemmove_up
    ldr r3, .Lmemmove_memcpy
    bx r3
.Lmemmove_down:
    subs r2, r2, #1
    ldrb r3, [r1, r2]
    strb r3, [r0, r2]
    bne .Lmemmove_down
    bx lr
.Lmemmove_up:
    adds r0, r0, r2
    adds r1, r1, r2
    rsbs r2, r2, #0
.Lmemmove_uloop:
    ldrb r3, [r1, r2]
    strb r3, [r0, r2]
    adds r2, r2, #1
    bne .Lmemmove_uloop
    bx lr

    .globl memmove
    .thumb_func
    .type memmove,%function
memmove:
    push {r0, lr}
    bl .Lmemmove_entry
    pop {r0, pc}
    .p2align 2
.Lmemmove_memcpy:
    .word __aeabi_memcpy
    .size __aeabi_memmove8, .-__aeabi_memmove8
    .size __aeabi_memmove4, .-__aeabi_memmove4
    .size __aeabi_memmove, .-__aeabi_memmove
    .size memmove, .-memmove
    .popsection
