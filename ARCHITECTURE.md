# LABUBUNTU Architecture Reference

## Memory Layout (x86_64)

```
Virtual Address Space (48-bit addressing):

0xFFFF_FFFF_FFFF_FFFF ┌────────────────────┐
                      │  Kernel Space      │
                      │  (High Half)        │ 
0xFFFF_8000_0000_0000 │  -256TB to 0       │  ← Kernel mapped here
                      │  Heap: -240GB      │
                      │  Code/Data/BSS     │
                      └────────────────────┘

0x0000_8000_0000_0000 │  (Unused)          │
                      │                    │
0x0000_7FFF_FFFF_FFFF ├────────────────────┤
                      │  User Space        │
                      │  (Low Half)         │  ← User programs
                      │  -128TB to 0       │
                      │  Stack (high)      │
                      │  Heap (dynamic)    │
                      │  Data/BSS          │
                      │  Code (low)        │
0x0000_0000_0000_0000 └────────────────────┘

Canonical forms:
- User: 0x0000XXXXXXXXXXXX (56 bits)
- Kernel: 0xFFFFXXXXXXXXXXXX (56 bits)
```

## Multiboot2 Header

```
Multiboot2 Header:
┌─────────────────────────────┐
│ magic (u32): 0xE85250D6     │  
├─────────────────────────────┤
│ arch (u32): 0 (i386)        │
├─────────────────────────────┤
│ size (u32)                  │
├─────────────────────────────┤
│ checksum (u32)              │
├─────────────────────────────┤
│ tags: [array of tags]       │
└─────────────────────────────┘

Tags:
- Memory map tag
- Video mode tag
- Entry point tag
- Etc.
```

## GDT (Global Descriptor Table)

```
┌──────────────────────────┐
│ [0] Null Descriptor      │  Required
│ [1] Kernel Code (R0)     │  64-bit
│ [2] Kernel Data (R0)     │  64-bit
│ [3] User Code (R3)       │  64-bit
│ [4] User Data (R3)       │  64-bit
│ [5] TSS (Task State Seg) │  For IST
└──────────────────────────┘
```

## IDT (Interrupt Descriptor Table)

```
Entries 0-31:   CPU Exceptions
├─ 0: #DE Divide by Zero
├─ 1: #DB Debug
├─ 2: NMI Non-maskable Interrupt
├─ 3: #BP Breakpoint
├─ 4: #OF Overflow
├─ 5: #BR Bound Range
├─ 6: #UD Invalid Opcode
├─ 7: #NM No Math Coprocessor
├─ 8: #DF Double Fault
├─ 10: #TS Invalid TSS
├─ 11: #NP Segment Not Present
├─ 12: #SS Stack Fault
├─ 13: #GP General Protection
├─ 14: #PF Page Fault
├─ 16: #MF Math Fault
├─ 17: #AC Alignment Check
├─ 18: #MC Machine Check
└─ 19: #XM SIMD Exception

Entries 32-47:  Hardware IRQs (PIC)
├─ 32/33: Timer/Keyboard
├─ 34-39: Parallel/Serial
├─ 40-47: Secondary IRQs
└─ 48+: Advanced Programmable IRQ Controller (APIC)
```

## Process State Machine

```
        Created
           │
           ↓
        Ready ←─────────────────┐
           │                    │
           ↓ (Scheduled)        │ (Preempted)
        Running                 │
           │                    │
           ├─→ Blocked ─────────┘
           │
           ↓ (Terminated)
        Terminated (Zombie)
           │
           ↓
        (Reaped - removed)
```

## System Call Convention (x86_64 AMD64 ABI)

### Arguments (input):
```
Arg 0: RDI
Arg 1: RSI
Arg 2: RDX
Arg 3: RCX
Arg 4: R8
Arg 5: R9
Arg 6+: Stack
```

### Syscall number (input):
```
RAX = syscall number
```

### Return value:
```
RAX = return value (signed 64-bit)
```

### Example: write() syscall

```
mov $1, %rax        # SYS_WRITE = 1
mov fd, %rdi        # arg 0: fd
mov buffer, %rsi    # arg 1: buffer
mov count, %rdx     # arg 2: count
syscall             # Invoke syscall
```

## Paging (4KB pages)

```
Virtual Address Format (4KB page):
┌──────────────────────────────────┐
│ PML4E (9) │ PDP (9) │ PD (9) │ PT (9) │ Offset (12) │
└──────────────────────────────────┘
 ↑                                  ↑
 63                                 0

Page Table Walk:
1. PML4E = CR3 + (VA[47:39] * 8)          → Level 4 page table
2. PDPE = *PML4E + (VA[38:30] * 8)        → Level 3 page table
3. PDE = *PDPE + (VA[29:21] * 8)          → Level 2 page table
4. PTE = *PDE + (VA[20:12] * 8)           → Level 1 page table
5. PA = (*PTE & ~0xFFF) + (VA[11:0])      → Physical address
```

## Page Table Entry Format

```
Page Table Entry (8 bytes):
┌────────────────────────────────────┐
│ Bits 63-52 │ Bits 51-12 │ Bits 11-0 │
├────────────────────────────────────┤
│ Used by SW │ Physical Address (40b) │ Flags │
└────────────────────────────────────┘

Flags:
Bit 0: Present (P)
Bit 1: Write (W) - 0=read-only, 1=writable
Bit 2: User/Supervisor (U/S) - 0=kernel, 1=user
Bit 3: Write-Through (PWT)
Bit 4: Cache Disabled (PCD)
Bit 5: Accessed (A)
Bit 6: Dirty (D) (page table only)
Bit 7: Huge Page (PS)
Bit 8: Global (G)
Bits 9-11: AVL (Available for software)
Bits 52-62: Used by software
```

## CR3 (Page Directory Pointer Register)

```
CR3 Format:
┌──────────────────────────────────┐
│ Bits 63-52 │ Bits 51-12 │ Bits 11-0 │
├──────────────────────────────────┤
│ Reserved   │ PML4 Base  │ Flags     │
└──────────────────────────────────┘

Usage:
- mov %rax, %cr3       # Load page table
- mov %cr3, %rax       # Read page table address
```

## Interrupt Stack Frame

```
SS                             ← RSP before IRET
RSP
RFLAGS (Flags register)
CS
RIP
Error Code (if applicable)     ← RSP after exception/interrupt
```

## Syscall/Sysret

```
User calling kernel:
mov rax, syscall_num    # RAX = syscall number
mov rdi, arg0           # RDI, RSI, RDX = args 0-2
mov rsi, arg1
mov rdx, arg2
syscall                 # Invoke syscall
                        # RCX = saved RIP
                        # R11 = saved RFLAGS
                        # Result in RAX

Kernel returning to user:
sysretq                 # Return to user
                        # Restores from saved RCX, R11
```

## Process Control Block (PCB)

```
struct ProcessControlBlock {
    pid: u32,              // Process ID
    ppid: u32,             // Parent PID
    state: ProcessState,   // Running, Ready, Blocked, etc
    priority: u32,         // Priority (0-255)
    cpu_time: u64,         // Total CPU time used
    page_table: u64,       // CR3 value (page table base)
    
    // CPU Context (for context switch)
    context: {
        rax, rbx, rcx, rdx, rsi, rdi, rbp, r8-r15: u64,
        rip: u64,          // Instruction pointer
        rsp: u64,          // Stack pointer
        rflags: u64,       // Flags
    },
    
    // Signal handling
    signal_handlers: [SigHandler; 32],
    pending_signals: u32,
    
    // File descriptors
    fds: [Option<FileHandle>; 256],
    
    // Memory
    vm_start: u64,         // Virtual memory start
    vm_end: u64,           // Virtual memory end
    heap_brk: u64,         // Heap break
}
```

## Timer Interrupt (PIT)

```
PIT 8254 Setup:

Mode 2 (Rate Generator):
- Generates interrupts at fixed interval
- Divisor = Base Frequency / Desired Frequency
- Base Frequency = 1193182 Hz

Example:
- Frequency: 100 Hz (10ms ticks)
- Divisor = 1193182 / 100 = 11931

Registers:
- 0x40: Counter Channel 0 (I/O)
- 0x41: Counter Channel 1
- 0x42: Counter Channel 2
- 0x43: Control Word
```

---

**References:**
- Intel System Developer Manual
- x86-64 System V ABI
- OSDev Wiki
