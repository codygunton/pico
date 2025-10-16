# Pico RISC-V Emulator Notes

## Project Overview
- **Name**: Pico 
- **Type**: Zero-knowledge virtual machine (zkVM) for RISC-V
- **Architecture**: RISC-V 32-bit with Integer and Multiply extensions (RV32IM)
- **Purpose**: Executes RISC-V programs and generates cryptographic proofs of execution

## RISC-V Emulator Implementation

### Location
- **Main Implementation**: `vm/src/emulator/riscv/emulator/mod.rs`
- **Core Struct**: `RiscvEmulator` (lines 247-1421)
- **Key Components**:
  - State management: `RiscvEmulationState`
  - Memory system: Custom memory implementation with snapshots
  - Instruction execution: Both simple and trace modes
  - Syscall support: Extensible syscall mapping system

### Build Command
```bash
# Build the library
cargo build --package pico-vm --lib

# Build test examples
cargo build --package pico-vm --example test_riscv_emulator
cargo build --package pico-vm --example test_riscv
```

## Testing Infrastructure

### Test Programs
The project uses **custom test ELF files** rather than standard riscv-tests or riscv-arch-tests:
- **Location**: `vm/src/compiler/test_elf/`
- **Test ELFs**:
  - `riscv32im-pico-fibonacci-elf`
  - `riscv32im-pico-fibonacci-sha-elf`
  - `riscv32im-pico-keccak-elf`
  - `riscv32im-pico-poseidon2-elf`
  - `riscv32im-pico-precompile-elf`

### Test Examples
- `vm/examples/test_riscv_emulator.rs` - Direct emulator testing
- `vm/examples/test_riscv.rs` - Full proving pipeline test
- `vm/examples/test_e2e.rs` - End-to-end tests
- `vm/examples/test_patches.rs` - Patch testing

### Target Architecture
- **Custom Target**: `riscv32im-pico-zkvm-elf`
- **Based on**: RISC0 zkVM toolchain (see `sdk/cli/src/subcommand/config.toml`)
- **ISA**: RV32IM (32-bit RISC-V with Integer and Multiply extensions)

## Compilation Process

### For Test Programs
Programs are compiled using:
- Custom Rust target: `riscv32im-pico-zkvm-elf`
- Build system in: `sdk/cli/src/build/build.rs`
- Assembly helpers compiled with: `clang-14 -target riscv32 -march=rv32im`

### Key Files
- Compiler: `vm/src/compiler/riscv/compiler.rs`
- Program structure: `vm/src/compiler/riscv/program.rs`
- Instruction handling: `vm/src/compiler/riscv/instruction.rs`

## Compatibility Testing Approach

**Note**: This project does NOT use standard riscv-tests or riscv-arch-tests suites.

Instead, they:
1. Use custom test ELF files for specific functionality (fibonacci, keccak, sha, etc.)
2. Test the emulator through example programs that exercise different RISC-V features
3. Focus on zkVM-specific requirements rather than full ISA compliance

## Running Tests

### Basic Emulator Test
```bash
# Run with default fibonacci test
cargo run --example test_riscv_emulator -- --elf fibonacci --n 10

# Run with keccak test
cargo run --example test_riscv_emulator -- --elf keccak --n 5

# Available test programs: fibonacci, keccak, poseidon2, precompile
```

### Field Options
- `--field bb` - BabyBear field
- `--field kb` - KoalaBear field  
- `--field m31` - Mersenne31 field

## Key Observations

1. **No Standard Test Suite**: The project does not use riscv-tests or riscv-arch-tests
2. **Custom Target**: Uses a zkVM-specific RISC-V target based on RISC0's toolchain
3. **Focus on Proving**: Tests emphasize proof generation correctness rather than ISA compliance
4. **Limited ISA**: Implements RV32IM subset focused on zkVM requirements
5. **Test Coverage**: Custom tests for cryptographic operations (keccak, sha, poseidon2)

## Testing Philosophy

**NO INDIVIDUAL OPCODE TESTS**: The project does not have unit tests for individual RISC-V instructions (ADD, JALR, BEQ, etc.). Instead:

1. **Integration Testing Only**: Tests run complete programs (fibonacci, keccak) that exercise various instructions
2. **Proof-Based Verification**: The zkVM constraint system acts as the correctness check for instruction execution
3. **Constraint Checking**: Each instruction has constraint implementations (e.g., `vm/src/chips/chips/alu/add_sub/constraints.rs` for ADD/SUB)
4. **End-to-End Focus**: CI runs complete programs and verifies the proofs can be generated and validated

This approach means:
- If an instruction is implemented incorrectly, the proof generation will fail
- The constraint system enforces correct instruction semantics
- Testing happens at the program level, not instruction level
- There are no traditional unit tests for opcodes like ADD, JALR, LW, etc.