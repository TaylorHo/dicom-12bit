use clap::Parser;
use std::path::PathBuf;

mod compress;
mod info;

#[derive(Parser, Debug)]
#[command(version, about, arg_required_else_help(true))]
struct Cli {
    /// Input DICOM file
    #[arg(value_name = "INPUT")]
    input: PathBuf,

    /// Output file path
    #[arg(value_name = "OUTPUT")]
    output: PathBuf,
}

fn main() {
    let cli: Cli = Cli::parse();

    let bit_info = match info::detect_bit_info(&cli.input) {
        Ok(info) => {
            println!("Input DICOM Bit Information:");
            println!(
                "  Container size (Bits Allocated): {} bits",
                info.bits_allocated
            );
            println!(
                "  Actual bit depth (Bits Stored):  {} bits",
                info.bits_stored
            );
            info
        }
        Err(e) => {
            eprintln!("Error reading DICOM file: {}", e);
            std::process::exit(1);
        }
    };

    println!("\nCompressing to 12-bit format...");
    match compress::compress_to_12bit(
        &cli.input,
        &cli.output,
        bit_info.bits_allocated,
        bit_info.bits_stored,
    ) {
        Ok(()) => {
            println!(
                "\nSuccessfully saved compressed DICOM to: {}",
                cli.output.display()
            );
        }
        Err(e) => {
            eprintln!("Error compressing DICOM file: {}", e);
            std::process::exit(1);
        }
    }
}
