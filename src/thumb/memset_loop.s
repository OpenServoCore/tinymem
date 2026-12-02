// memset and the __aeabi_memset and __aeabi_memclr families, byte loop.
// memset takes r0 dst, r1 byte, r2 n and returns dst in r0. __aeabi_memset
// takes r0 dst, r1 n, r2 byte. __aeabi_memclr takes r0 dst, r1 n.
//
// The ABI gives the entries that end in 4 and 8 a pointer that is 4-byte
// aligned, so they store words first and leave the last 0 to 3 bytes to the
// byte loop. They advance r0, which the ABI allows since they return nothing.
// The byte loop stores bytes n - 1 down to 0 through an index and keeps r0.
    .syntax unified
    .thumb
    .pushsection .text.memset,"ax",%progbits
    .p2align 1
    .globl memset
    .thumb_func
    .type memset,%function
memset:
    movs r3, r1
    movs r1, r2
    movs r2, r3
    b .Lmemset_next
    .globl __aeabi_memclr
    .thumb_func
    .type __aeabi_memclr,%function
__aeabi_memclr:
    movs r2, #0
    b .Lmemset_next
    .globl __aeabi_memclr8
    .thumb_func
    .type __aeabi_memclr8,%function
__aeabi_memclr8:
    .globl __aeabi_memclr4
    .thumb_func
    .type __aeabi_memclr4,%function
__aeabi_memclr4:
    movs r2, #0
    .globl __aeabi_memset8
    .thumb_func
    .type __aeabi_memset8,%function
__aeabi_memset8:
    .globl __aeabi_memset4
    .thumb_func
    .type __aeabi_memset4,%function
__aeabi_memset4:
    uxtb r2, r2
    lsls r3, r2, #8
    orrs r2, r3
    lsls r3, r2, #16
    orrs r2, r3
    subs r1, r1, #4
    blo .Lmemset_tail
.Lmemset_word:
    stmia r0!, {r2}
    subs r1, r1, #4
    bhs .Lmemset_word
.Lmemset_tail:
    adds r1, r1, #4
    .globl __aeabi_memset
    .thumb_func
    .type __aeabi_memset,%function
__aeabi_memset:
    b .Lmemset_next
.Lmemset_byte:
    strb r2, [r0, r1]
.Lmemset_next:
    subs r1, r1, #1
    bhs .Lmemset_byte
    bx lr
    .size memset, .-memset
    .size __aeabi_memclr, .-__aeabi_memclr
    .size __aeabi_memclr8, .-__aeabi_memclr8
    .size __aeabi_memclr4, .-__aeabi_memclr4
    .size __aeabi_memset8, .-__aeabi_memset8
    .size __aeabi_memset4, .-__aeabi_memset4
    .size __aeabi_memset, .-__aeabi_memset
    .popsection
