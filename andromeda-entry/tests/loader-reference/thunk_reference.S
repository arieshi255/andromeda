/*
 * Independent x86-64 GAS reference for loader/thunk.rs.
 *
 * The generated context.inc supplies only the ABI offsets and the two fixed
 * test addresses.  The instruction order, register choices, and branch encodings in
 * this file are authored independently of Code's byte emitter.  Explicit
 * bytes are used where the Rust emitter deliberately fixes a disp32/short or
 * near encoding; each such sequence has its Intel-syntax instruction beside
 * it so the reference remains reviewable.
 */
.intel_syntax noprefix
.include "context.inc"

.text
.global thunk_reference
thunk_reference:
  /* push r15; push rax */
  .byte 0x41, 0x57, 0x50
  /* mov rax, CONTEXT_ADDRESS; mov r15, rax */
  .byte 0x48, 0xb8
  .quad CONTEXT_ADDRESS
  .byte 0x49, 0x89, 0xc7

  /* mov rax, [rsp+0]; mov [r15+GPR_RAX], rax */
  .byte 0x48, 0x8b, 0x44, 0x24, 0x00
  .byte 0x49, 0x89, 0x87
  .long GPR_RAX
  /* mov rax, [rsp+8]; mov [r15+GPR_R15], rax */
  .byte 0x48, 0x8b, 0x44, 0x24, 0x08
  .byte 0x49, 0x89, 0x87
  .long GPR_R15
  /* lea rax, [rsp+16]; mov [r15+GPR_RSP], rax */
  .byte 0x48, 0x8d, 0x44, 0x24, 0x10
  .byte 0x49, 0x89, 0x87
  .long GPR_RSP

  /* Store every non-scratch GPR with a fixed disp32 encoding. */
  .byte 0x49, 0x89, 0x9f; .long GPR_RBX /* mov [r15+GPR_RBX], rbx */
  .byte 0x49, 0x89, 0x8f; .long GPR_RCX /* mov [r15+GPR_RCX], rcx */
  .byte 0x49, 0x89, 0x97; .long GPR_RDX /* mov [r15+GPR_RDX], rdx */
  .byte 0x49, 0x89, 0xaf; .long GPR_RBP /* mov [r15+GPR_RBP], rbp */
  .byte 0x49, 0x89, 0xb7; .long GPR_RSI /* mov [r15+GPR_RSI], rsi */
  .byte 0x49, 0x89, 0xbf; .long GPR_RDI /* mov [r15+GPR_RDI], rdi */
  .byte 0x4d, 0x89, 0x87; .long GPR_R8  /* mov [r15+GPR_R8], r8 */
  .byte 0x4d, 0x89, 0x8f; .long GPR_R9  /* mov [r15+GPR_R9], r9 */
  .byte 0x4d, 0x89, 0x97; .long GPR_R10 /* mov [r15+GPR_R10], r10 */
  .byte 0x4d, 0x89, 0x9f; .long GPR_R11 /* mov [r15+GPR_R11], r11 */
  .byte 0x4d, 0x89, 0xa7; .long GPR_R12 /* mov [r15+GPR_R12], r12 */
  .byte 0x4d, 0x89, 0xaf; .long GPR_R13 /* mov [r15+GPR_R13], r13 */
  .byte 0x4d, 0x89, 0xb7; .long GPR_R14 /* mov [r15+GPR_R14], r14 */

  /* pushfq; pop rax; mov [r15+RFLAGS], rax */
  .byte 0x9c, 0x58
  .byte 0x49, 0x89, 0x87
  .long RFLAGS

  /* XSAVE with the mask's low/high halves in EAX/EDX and [r15+XSAVE]. */
  .byte 0x49, 0x8b, 0x87; .long XSAVE_MASK /* mov rax, [r15+XSAVE_MASK] */
  .byte 0x48, 0x89, 0xc2                 /* mov rdx, rax */
  .byte 0x48, 0xc1, 0xea, 0x20           /* shr rdx, 32 */
  .byte 0x49, 0x8b, 0x8f; .long XSAVE    /* mov rcx, [r15+XSAVE] */
  .byte 0x48, 0x0f, 0xae, 0x21           /* xsave64 [rcx] */

  /* mov dword ptr [r15+CONTROL], 1; mov dword ptr [r15+AT_ENTRY], 1 */
  .byte 0x41, 0xc7, 0x87; .long CONTROL; .long 1
  .byte 0x41, 0xc7, 0x87; .long AT_ENTRY; .long 1

wait_loop:
  /* cmp dword ptr [r15+CONTROL], 2; jne short wait_loop */
  .byte 0x41, 0x83, 0xbf; .long CONTROL; .byte 2
  .byte 0x75
  .byte wait_loop - . - 1
  /* and rsp, -16; sub rsp, 32 */
  .byte 0x48, 0x83, 0xe4, 0xf0, 0x48, 0x83, 0xec, 0x20

  /* LoadLibraryW(path), storing its HMODULE. */
  .byte 0x49, 0x8b, 0x8f; .long PATH       /* mov rcx, [r15+PATH] */
  .byte 0x41, 0xff, 0x97; .long LOAD_LIBRARY_W /* call [r15+LOAD_LIBRARY_W] */
  .byte 0x49, 0x89, 0x87; .long MODULE
  .byte 0x48, 0x85, 0xc0                       /* test rax, rax */
  .byte 0x0f, 0x84
  .long load_failed - . - 4

  /* GetProcAddress(module, initialize_name). */
  .byte 0x49, 0x8b, 0x8f; .long MODULE
  .byte 0x49, 0x8b, 0x97; .long INITIALIZE_NAME
  .byte 0x41, 0xff, 0x97; .long GET_PROC_ADDRESS
  .byte 0x49, 0x89, 0x87; .long INITIALIZE_NAME
  .byte 0x48, 0x85, 0xc0
  .byte 0x0f, 0x84
  .long init_export_failed - . - 4

  /* call Initialize(NULL); save and check its DWORD result. */
  .byte 0x48, 0x31, 0xc9
  .byte 0x49, 0x8b, 0x87; .long INITIALIZE_NAME
  .byte 0xff, 0xd0
  .byte 0x41, 0x89, 0x87; .long INIT_RESULT
  .byte 0x85, 0xc0
  .byte 0x0f, 0x85
  .long init_failed - . - 4

  /* GetProcAddress(module, query_name). */
  .byte 0x49, 0x8b, 0x8f; .long MODULE
  .byte 0x49, 0x8b, 0x97; .long QUERY_NAME
  .byte 0x41, 0xff, 0x97; .long GET_PROC_ADDRESS
  .byte 0x49, 0x89, 0x87; .long QUERY_NAME
  .byte 0x48, 0x85, 0xc0
  .byte 0x0f, 0x84
  .long query_export_failed - . - 4

  /* status = { sizeof(status), 1 }; QueryStatus(&status). */
  .byte 0x41, 0xc7, 0x87; .long STATUS; .long 16
  .byte 0x41, 0xc7, 0x87; .long STATUS + 4; .long 1
  .byte 0x49, 0x8d, 0x8f; .long STATUS
  .byte 0x49, 0x8b, 0x87; .long QUERY_NAME
  .byte 0xff, 0xd0
  .byte 0x41, 0x89, 0x87; .long QUERY_RESULT
  .byte 0xe9
  .long finish - . - 4

load_failed:
init_export_failed:
init_failed:
query_export_failed:
finish:
  /* control = COMPLETE; SetEvent(completion_event). */
  .byte 0x41, 0xc7, 0x87; .long CONTROL; .long 3
  .byte 0x49, 0x8b, 0x8f; .long COMPLETION_EVENT
  .byte 0x41, 0xff, 0x97; .long SET_EVENT
  .byte 0x41, 0x89, 0x87; .long COMPLETION_SIGNAL_RESULT
  .byte 0x85, 0xc0
  .byte 0x0f, 0x84
  .long closed - . - 4

  /* WaitForSingleObject(release_event, INFINITE). */
  .byte 0x49, 0x8b, 0x8f; .long RELEASE_EVENT
  .byte 0xba, 0xff, 0xff, 0xff, 0xff
  .byte 0x41, 0xff, 0x97; .long WAIT_FOR_SINGLE_OBJECT
  .byte 0x41, 0x89, 0x87; .long RELEASE_WAIT_RESULT
  .byte 0x85, 0xc0
  .byte 0x0f, 0x85
  .long closed - . - 4
  /* cmp dword ptr [r15+CONTROL], 4; jne near closed */
  .byte 0x41, 0x83, 0xbf; .long CONTROL; .byte 4
  .byte 0x0f, 0x85
  .long closed - . - 4

  /* Restore XSAVE, original stack/entry, flags, and all GPRs. */
  .byte 0x49, 0x8b, 0x87; .long XSAVE_MASK
  .byte 0x48, 0x89, 0xc2
  .byte 0x48, 0xc1, 0xea, 0x20
  .byte 0x49, 0x8b, 0x8f; .long XSAVE
  .byte 0x48, 0x0f, 0xae, 0x29           /* xrstor64 [rcx] */
  .byte 0x49, 0x8b, 0x8f; .long GPR_RSP   /* mov rcx, [r15+GPR_RSP] */
  .byte 0x48, 0x89, 0xcc                 /* mov rsp, rcx */
  .byte 0x41, 0xff, 0xb7; .long RFLAGS   /* push qword ptr [r15+RFLAGS] */
  .byte 0x9d                             /* popfq */
  .byte 0x49, 0x8b, 0x9f; .long GPR_RBX
  .byte 0x49, 0x8b, 0x8f; .long GPR_RCX
  .byte 0x49, 0x8b, 0x97; .long GPR_RDX
  .byte 0x49, 0x8b, 0xaf; .long GPR_RBP
  .byte 0x49, 0x8b, 0xb7; .long GPR_RSI
  .byte 0x49, 0x8b, 0xbf; .long GPR_RDI
  .byte 0x4d, 0x8b, 0x87; .long GPR_R8
  .byte 0x4d, 0x8b, 0x8f; .long GPR_R9
  .byte 0x4d, 0x8b, 0x97; .long GPR_R10
  .byte 0x4d, 0x8b, 0x9f; .long GPR_R11
  .byte 0x4d, 0x8b, 0xa7; .long GPR_R12
  .byte 0x4d, 0x8b, 0xaf; .long GPR_R13
  .byte 0x4d, 0x8b, 0xb7; .long GPR_R14
  .byte 0x49, 0x8b, 0x87; .long GPR_RAX
  .byte 0x4d, 0x8b, 0xbf; .long GPR_R15
  /* jmp qword ptr [rip+0]; the following eight bytes are ENTRY_ADDRESS. */
  .byte 0xff, 0x25, 0, 0, 0, 0
  .quad ENTRY_ADDRESS

closed:
  /* control = ABORTED; pause; loop forever without returning to entry. */
  .byte 0x41, 0xc7, 0x87; .long CONTROL; .long 5
closed_loop:
  .byte 0xf3, 0x90
  .byte 0xe9
  .long closed_loop - . - 4
