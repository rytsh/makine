# GPU A=0x10000020, B=+4, OUT=+8. Each pair of words at rows
# contains four template bytes and two columns (image, 0xff).
        li s0, 0x10000020
        la s1, rows
        li s2, 8
next_row:
        lw t0, 0(s1)
        lw t1, 4(s1)
        sw t0, 0(s0)
        sw t1, 4(s0)
        lw t2, 8(s0)
        la t3, sums
        li t4, 4
lane:
        andi t5, t2, 15
        lw t6, 0(t3)
        add t6, t6, t5
        sw t6, 0(t3)
        srli t5, t2, 16
        andi t5, t5, 15
        lw t6, 4(t3)
        add t6, t6, t5
        sw t6, 4(t3)
        srli t2, t2, 4
        addi t3, t3, 8
        addi t4, t4, -1
        bnez t4, lane
        addi s1, s1, 8
        addi s2, s2, -1
        bnez s2, next_row

# Draw four bars, 2 pixels per percentage point. a0..a3 are scratch.
        la s1, sums
        li s2, 4
        li s3, 0x1100B540     # x=80, y=36
        li s4, 0x10000000
        la s5, ink
        lw s5, 0(s5)
        la s6, palette
        la s7, rows
bar:
        lw t0, 0(s1)
        lw t1, 4(s1)
        add t1, t1, s5
        li a0, 0
        beqz t1, print
        li t2, 200
        mul t0, t0, t2
        divu a0, t0, t1
print:
        li t0, 53
        sub t0, t0, s2
        sb t0, 0(s4)
        li t0, 58
        sb t0, 0(s4)
        li t0, 100
        mv t1, a0
        li t2, 10
digit:
        divu t3, t1, t0
        addi t3, t3, 48
        sb t3, 0(s4)
        remu t1, t1, t0
        divu t0, t0, t2
        bnez t0, digit
        li t0, 37
        sb t0, 0(s4)
        sb t2, 0(s4)
        lw a1, 0(s6)
# A 3x3 block per template pixel, next to its bar. The template for
# slot k is byte k of every A word, eight bytes between successive rows.
        li t0, 10432
        sub t0, s3, t0
        mv t1, s7
        li t2, 8
glyph_row:
        lbu t3, 0(t1)
        li t4, 8
glyph_bit:
        andi t5, t3, 1
        beqz t5, skip
        mv t5, t0
        li t6, 3
block:
        sw a1, 0(t5)
        sw a1, 4(t5)
        sw a1, 8(t5)
        addi t5, t5, 1280
        addi t6, t6, -1
        bnez t6, block
skip:
        srli t3, t3, 1
        addi t0, t0, 12
        addi t4, t4, -1
        bnez t4, glyph_bit
        li t5, 3744
        add t0, t0, t5
        addi t1, t1, 8
        addi t2, t2, -1
        bnez t2, glyph_row
        addi s7, s7, 1
        mv a2, s3
        slli a0, a0, 1
        li t0, 200
        li t1, 0x1e2824
        li t2, 2560
pixel:
        bnez a0, lit
        mv a1, t1
        j paint
lit:
        addi a0, a0, -1
paint:
        mv a3, a2
        li t3, 4
stripe:
        sw a1, 0(a3)
        sw a1, 1280(a3)
        add a3, a3, t2
        addi t3, t3, -1
        bnez t3, stripe
        addi a2, a2, 4
        addi t0, t0, -1
        bnez t0, pixel
        li t0, 51200
        add s3, s3, t0
        addi s1, s1, 8
        addi s6, s6, 4
        addi s2, s2, -1
        bnez s2, bar
        sw zero, 12(s4)
        ebreak
sums:   .space 32
palette: .word 0xF0AA68, 0x6EB6E6, 0x78D68C, 0xF0C86E

# WORKSHOP DATA: the default drawing is X. The workshop replaces this section.
ink: .word 16
rows:
    .word 0x02188100, 0xff81
    .word 0x0218423c, 0xff42
    .word 0x02182442, 0xff24
    .word 0x02ff1842, 0xff18
    .word 0x02ff1842, 0xff18
    .word 0x02182442, 0xff24
    .word 0x7e18423c, 0xff42
    .word 0x00188100, 0xff81
