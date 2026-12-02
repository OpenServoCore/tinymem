// memcmp and bcmp, one byte loop. r0 a, r1 b, r2 n. Returns in r0 the
// difference of the first unequal pair as unsigned bytes, or 0.
//
// r3 and r1 point past the end of each region and r2 counts from -n up to 0,
// so one add both steps the index and ends the loop.
    .syntax unified
    .thumb
    .pushsection .text.memcmp,"ax",%progbits
    .p2align 1
    .globl memcmp
    .thumb_func
    .type memcmp,%function
memcmp:
    .globl bcmp
    .thumb_func
    .type bcmp,%function
bcmp:
    push {r4, lr}
    adds r3, r0, r2
    adds r1, r1, r2
    movs r0, #0
    rsbs r2, r2, #0
    beq .Lmemcmp_ret
.Lmemcmp_loop:
    ldrb r0, [r3, r2]
    ldrb r4, [r1, r2]
    subs r0, r0, r4
    bne .Lmemcmp_ret
    adds r2, r2, #1
    bne .Lmemcmp_loop
.Lmemcmp_ret:
    pop {r4, pc}
    .size memcmp, .-memcmp
    .size bcmp, .-bcmp
    .popsection
