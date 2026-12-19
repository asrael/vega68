.section .vectors,"a"
.long	__stack_top
.long	_start
.rept	23
.long	v68_fault
.endr
.rept	3
.long	v68_rte_stub
.endr
.long	v68_hblank_isr
.long	v68_rte_stub
.long	v68_vblank_isr
.long	v68_rte_stub
.rept	224
.long	v68_fault
.endr

.text
.global	v68_fault

v68_fault:
	cmpi.l	#v68_peek_read, 2(%sp)
	beq	v68_peek_miss
	move.w	#0x2700, %sr
	movem.l	%d0-%d7/%a0-%a7, v68_fault_regs
	move.l	%sp, v68_fault_regs+64
	move.l	v68_monitor_sp, %sp
	jsr	v68_fault_dump

0:	bra	0b

.global	v68_peek

v68_peek:
	movea.l	4(%sp), %a0
	movea.l	%sp, %a1
	moveq	#0, %d0

v68_peek_read:
	move.b	(%a0), %d0
	rts

v68_peek_miss:
	movea.l	%a1, %sp
	moveq	#-1, %d0
	rts

.macro	isr name, handler
.global	\name

\name:
	movem.l	%d0-%d1/%a0-%a1, -(%sp)
	jsr	\handler
	movem.l	(%sp)+, %d0-%d1/%a0-%a1
	rte
.endm

	isr	v68_hblank_isr, v68_hblank
	isr	v68_vblank_isr, v68_vblank

.global	v68_rte_stub

v68_rte_stub:
	rte
