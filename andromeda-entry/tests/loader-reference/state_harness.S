/* In-process state-preservation bridge for the emitted loader thunk. */
.intel_syntax noprefix

.text

.extern g_thunk
.extern g_expected_rsp
.extern g_expected_rflags
.extern g_caller_rbx
.extern g_caller_rbp
.extern g_caller_rsi
.extern g_caller_rdi
.extern g_caller_r12
.extern g_caller_r13
.extern g_caller_r14
.extern g_caller_r15
.extern g_caller_fxsave
.extern g_before_fxsave
.extern g_after_fxsave
.extern g_before_ymm0
.extern g_before_ymm1
.extern g_before_ymm2
.extern g_before_ymm3
.extern g_before_ymm4
.extern g_before_ymm5
.extern g_after_ymm0
.extern g_after_ymm1
.extern g_after_ymm2
.extern g_after_ymm3
.extern g_after_ymm4
.extern g_after_ymm5
.extern g_after_rax
.extern g_after_rbx
.extern g_after_rcx
.extern g_after_rdx
.extern g_after_rsp
.extern g_after_rbp
.extern g_after_rsi
.extern g_after_rdi
.extern g_after_r8
.extern g_after_r9
.extern g_after_r10
.extern g_after_r11
.extern g_after_r12
.extern g_after_r13
.extern g_after_r14
.extern g_after_r15
.extern g_after_rflags

.global run_probe
run_probe:
  /* Preserve the C caller before installing deliberately nonvolatile sentinels. */
  mov QWORD PTR [rip + g_caller_rbx], rbx
  mov QWORD PTR [rip + g_caller_rbp], rbp
  mov QWORD PTR [rip + g_caller_rsi], rsi
  mov QWORD PTR [rip + g_caller_rdi], rdi
  mov QWORD PTR [rip + g_caller_r12], r12
  mov QWORD PTR [rip + g_caller_r13], r13
  mov QWORD PTR [rip + g_caller_r14], r14
  mov QWORD PTR [rip + g_caller_r15], r15
  fxsave [rip + g_caller_fxsave]

  /* The call below pushes its return address; this is the RSP the thunk must restore. */
  lea r8, [rsp - 8]
  mov QWORD PTR [rip + g_expected_rsp], r8

  /* Distinct sentinels for every GPR except RSP, whose real stack remains valid. */
  mov rax, 0x1111111111111111
  mov rbx, 0x2222222222222222
  mov rcx, 0x3333333333333333
  mov rdx, 0x4444444444444444
  mov rbp, 0x5555555555555555
  mov rsi, 0x6666666666666666
  mov rdi, 0x7777777777777777
  mov r8,  0x8888888888888888
  mov r9,  0x9999999999999999
  mov r10, 0xaaaaaaaaaaaaaaaa
  mov r11, 0xbbbbbbbbbbbbbbbb
  mov r12, 0xcccccccccccccccc
  mov r13, 0xdddddddddddddddd
  mov r14, 0xeeeeeeeeeeeeeeee
  mov r15, 0xffffffffffffffff

  /* Known XMM/YMM patterns; YMM upper halves are checked separately. */
  vmovdqu ymm0, YMMWORD PTR [rip + ymm_pattern0]
  vmovdqu ymm1, YMMWORD PTR [rip + ymm_pattern1]
  vmovdqu ymm2, YMMWORD PTR [rip + ymm_pattern2]
  vmovdqu ymm3, YMMWORD PTR [rip + ymm_pattern3]
  vmovdqu ymm4, YMMWORD PTR [rip + ymm_pattern4]
  vmovdqu ymm5, YMMWORD PTR [rip + ymm_pattern5]
  fld QWORD PTR [rip + x87_value0]
  fld QWORD PTR [rip + x87_value1]

  /* Arithmetic flags are known and DF is explicitly clear. */
  push 0x246
  popfq
  pushfq
  pop QWORD PTR [rip + g_expected_rflags]

  /* These stores do not alter the machine state being measured. */
  fxsave [rip + g_before_fxsave]
  vmovdqu YMMWORD PTR [rip + g_before_ymm0], ymm0
  vmovdqu YMMWORD PTR [rip + g_before_ymm1], ymm1
  vmovdqu YMMWORD PTR [rip + g_before_ymm2], ymm2
  vmovdqu YMMWORD PTR [rip + g_before_ymm3], ymm3
  vmovdqu YMMWORD PTR [rip + g_before_ymm4], ymm4
  vmovdqu YMMWORD PTR [rip + g_before_ymm5], ymm5

  /* The thunk address is a copied, patched code blob, not a child process. */
  call QWORD PTR [rip + g_thunk]

  /* state_bridge has captured the test sentinels; now restore the C ABI caller. */
  fxrstor [rip + g_caller_fxsave]
  mov rbx, QWORD PTR [rip + g_caller_rbx]
  mov rbp, QWORD PTR [rip + g_caller_rbp]
  mov rsi, QWORD PTR [rip + g_caller_rsi]
  mov rdi, QWORD PTR [rip + g_caller_rdi]
  mov r12, QWORD PTR [rip + g_caller_r12]
  mov r13, QWORD PTR [rip + g_caller_r13]
  mov r14, QWORD PTR [rip + g_caller_r14]
  mov r15, QWORD PTR [rip + g_caller_r15]
  xor eax, eax
  ret

.global state_bridge
state_bridge:
  /* Capture all restored GPRs before using any register for bookkeeping. */
  mov QWORD PTR [rip + g_after_rax], rax
  mov QWORD PTR [rip + g_after_rbx], rbx
  mov QWORD PTR [rip + g_after_rcx], rcx
  mov QWORD PTR [rip + g_after_rdx], rdx
  mov QWORD PTR [rip + g_after_rsp], rsp
  mov QWORD PTR [rip + g_after_rbp], rbp
  mov QWORD PTR [rip + g_after_rsi], rsi
  mov QWORD PTR [rip + g_after_rdi], rdi
  mov QWORD PTR [rip + g_after_r8], r8
  mov QWORD PTR [rip + g_after_r9], r9
  mov QWORD PTR [rip + g_after_r10], r10
  mov QWORD PTR [rip + g_after_r11], r11
  mov QWORD PTR [rip + g_after_r12], r12
  mov QWORD PTR [rip + g_after_r13], r13
  mov QWORD PTR [rip + g_after_r14], r14
  mov QWORD PTR [rip + g_after_r15], r15
  pushfq
  pop QWORD PTR [rip + g_after_rflags]
  fxsave [rip + g_after_fxsave]
  vmovdqu YMMWORD PTR [rip + g_after_ymm0], ymm0
  vmovdqu YMMWORD PTR [rip + g_after_ymm1], ymm1
  vmovdqu YMMWORD PTR [rip + g_after_ymm2], ymm2
  vmovdqu YMMWORD PTR [rip + g_after_ymm3], ymm3
  vmovdqu YMMWORD PTR [rip + g_after_ymm4], ymm4
  vmovdqu YMMWORD PTR [rip + g_after_ymm5], ymm5
  mov eax, 1
  ret

.global stress_clobber
stress_clobber:
  /* Only volatile GPRs and XMM/YMM0-5 are intentionally disturbed. */
  mov rax, 0xa5a5a5a5a5a5a5a5
  mov rcx, 0xc3c3c3c3c3c3c3c3
  mov rdx, 0xd4d4d4d4d4d4d4d4
  mov r8,  0x0808080808080808
  mov r9,  0x0909090909090909
  mov r10, 0x1010101010101010
  mov r11, 0x1111111111111111
  pxor xmm0, xmm0
  pxor xmm1, xmm1
  pxor xmm2, xmm2
  pxor xmm3, xmm3
  pxor xmm4, xmm4
  pxor xmm5, xmm5
  vpxor ymm0, ymm0, ymm0
  vpxor ymm1, ymm1, ymm1
  vpxor ymm2, ymm2, ymm2
  vpxor ymm3, ymm3, ymm3
  vpxor ymm4, ymm4, ymm4
  vpxor ymm5, ymm5, ymm5
  fninit
  ret

.section .rdata,"dr"
.align 32
ymm_pattern0:
  .byte 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07
  .byte 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f
  .byte 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17
  .byte 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f
ymm_pattern1:
  .byte 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27
  .byte 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f
  .byte 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37
  .byte 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f
ymm_pattern2:
  .byte 0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47
  .byte 0x48, 0x49, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4f
  .byte 0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57
  .byte 0x58, 0x59, 0x5a, 0x5b, 0x5c, 0x5d, 0x5e, 0x5f
ymm_pattern3:
  .byte 0x60, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67
  .byte 0x68, 0x69, 0x6a, 0x6b, 0x6c, 0x6d, 0x6e, 0x6f
  .byte 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77
  .byte 0x78, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x7e, 0x7f
ymm_pattern4:
  .byte 0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87
  .byte 0x88, 0x89, 0x8a, 0x8b, 0x8c, 0x8d, 0x8e, 0x8f
  .byte 0x90, 0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97
  .byte 0x98, 0x99, 0x9a, 0x9b, 0x9c, 0x9d, 0x9e, 0x9f
ymm_pattern5:
  .byte 0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7
  .byte 0xa8, 0xa9, 0xaa, 0xab, 0xac, 0xad, 0xae, 0xaf
  .byte 0xb0, 0xb1, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7
  .byte 0xb8, 0xb9, 0xba, 0xbb, 0xbc, 0xbd, 0xbe, 0xbf
x87_value0:
  .quad 0x3ff199999999999a /* 1.1 */
x87_value1:
  .quad 0x400599999999999a /* 2.7 */
