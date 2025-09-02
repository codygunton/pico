use clap::Parser;
use p3_baby_bear::BabyBear;
use pico_vm::compiler::riscv::compiler::{Compiler, SourceType};
use pico_vm::emulator::riscv::riscv_emulator::RiscvEmulator;
use pico_vm::emulator::opts::EmulatorOpts;
use std::fs;
use std::io::Write;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "pico-riscof")]
#[command(about = "Pico ZKVM RISCOF compatibility runner")]
struct Args {
    /// ELF file to execute
    #[arg(long)]
    elf: PathBuf,
    
    /// Output signature file
    #[arg(long)]
    signatures: Option<PathBuf>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    
    // Load and compile ELF
    let elf_bytes = fs::read(&args.elf)?;
    let program = Compiler::new(SourceType::RISCV, &elf_bytes).compile();
    
    // Create emulator
    let opts = EmulatorOpts::default();
    let mut emulator = RiscvEmulator::new_single::<BabyBear>(
        program,
        opts,
        None,
    );
    
    // Execute program - ignore errors as tests may halt with ecall
    loop {
        let mut batch_records = vec![];
        let result = emulator
            .emulate_batch(&mut |record| batch_records.push(record));
        
        // Check if done, either successfully or with an error
        match result {
            Ok(true) => break,  // Normal completion
            Ok(false) => continue,  // Continue execution
            Err(_) => break,  // Error (likely ecall halt) - still try to collect signatures
        }
    }
    
    // Collect and write signatures if requested
    if let Some(sig_path) = args.signatures {
        if let Some(signatures) = emulator.collect_signatures() {
            let mut file = fs::File::create(sig_path)?;
            for sig in signatures {
                writeln!(file, "{:08x}", sig)?;
            }
        } else {
            // Create empty signature file if no signatures found
            fs::File::create(sig_path)?;
        }
    }
    
    Ok(())
}