// memset and the __aeabi_memset and __aeabi_memclr families, unrolled.
// memset takes r0 dst, r1 byte, r2 n and returns dst in r0. __aeabi_memset
// takes r0 dst, r1 n, r2 byte. __aeabi_memclr takes r0 dst, r1 n.
//
// The shape of the unrolled memcpy with one 2-byte strb per byte, so the jump
// goes to .Lmemset_end - 2 * n. The entries that end in 4 and 8 store words
// first, as in the byte loop build. The block loop advances r0, so memset
// saves r0 around a call.
    .syntax unified
    .thumb
    .pushsection .text.memset,"ax",%progbits
    .p2align 2
    .globl __aeabi_memclr
    .thumb_func
    .type __aeabi_memclr,%function
__aeabi_memclr:
    movs r2, #0
    b .Lmemset_entry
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
.Lmemset_entry:
    cmp r1, #16
    bhi .Lmemset_blk
.Lmemset_small:
    lsls r1, r1, #1
    adr r3, .Lmemset_end
    subs r3, r3, r1
    mov pc, r3
    .p2align 2
.Lmemset_run:
    strb r2, [r0, #15]
    strb r2, [r0, #14]
    strb r2, [r0, #13]
    strb r2, [r0, #12]
    strb r2, [r0, #11]
    strb r2, [r0, #10]
    strb r2, [r0, #9]
    strb r2, [r0, #8]
    strb r2, [r0, #7]
    strb r2, [r0, #6]
    strb r2, [r0, #5]
    strb r2, [r0, #4]
    strb r2, [r0, #3]
    strb r2, [r0, #2]
    strb r2, [r0, #1]
    strb r2, [r0, #0]
.Lmemset_end:
    .org .Lmemset_run + 32
    bx lr

    .p2align 2
.Lmemset_blk:
    strb r2, [r0, #0]
    strb r2, [r0, #1]
    strb r2, [r0, #2]
    strb r2, [r0, #3]
    strb r2, [r0, #4]
    strb r2, [r0, #5]
    strb r2, [r0, #6]
    strb r2, [r0, #7]
    strb r2, [r0, #8]
    strb r2, [r0, #9]
    strb r2, [r0, #10]
    strb r2, [r0, #11]
    strb r2, [r0, #12]
    strb r2, [r0, #13]
    strb r2, [r0, #14]
    strb r2, [r0, #15]
    adds r0, r0, #16
    subs r1, r1, #16
    cmp r1, #16
    bhi .Lmemset_blk
    b .Lmemset_small

    .globl memset
    .thumb_func
    .type memset,%function
memset:
    push {r0, lr}
    movs r3, r1
    movs r1, r2
    movs r2, r3
    bl .Lmemset_entry
    pop {r0, pc}
    .size memset, .-memset
    .size __aeabi_memclr, .-__aeabi_memclr
    .size __aeabi_memclr8, .-__aeabi_memclr8
    .size __aeabi_memclr4, .-__aeabi_memclr4
    .size __aeabi_memset8, .-__aeabi_memset8
    .size __aeabi_memset4, .-__aeabi_memset4
    .size __aeabi_memset, .-__aeabi_memset
    .popsection
