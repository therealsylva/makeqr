use anyhow::Result;
use clap::Parser as ClapParser;
use clap::ValueEnum;
use inquire::{Confirm, Select, Text};
use qrcode::QrCode;
use qrcode::render::unicode;
use std::io::{self, Write};
use std::fmt;

#[derive(Clone, ValueEnum, Debug)]
enum Size {
    Small,
    Medium,
    Large,
}

impl fmt::Display for Size {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Size::Small => write!(f, "Small"),
            Size::Medium => write!(f, "Medium"),
            Size::Large => write!(f, "Large"),
        }
    }
}

#[derive(Clone, ValueEnum, Debug)]
enum ErrorLevel {
    L,
    M,
    Q,
    H,
}

impl fmt::Display for ErrorLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorLevel::L => write!(f, "L"),
            ErrorLevel::M => write!(f, "M"),
            ErrorLevel::Q => write!(f, "Q"),
            ErrorLevel::H => write!(f, "H"),
        }
    }
}

#[derive(ClapParser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    text: Option<String>,

    #[arg(short, long, value_enum, default_value_t = Size::Medium)]
    size: Size,

    #[arg(short, long, value_enum, default_value_t = ErrorLevel::M)]
    level: ErrorLevel,
}

fn main() {
    let args = Args::parse();

    if args.text.is_some() {
        if let Err(e) = run_direct_mode(args) {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    } else {
        if let Err(e) = run_interactive_mode() {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

fn run_direct_mode(args: Args) -> Result<()> {
    let text = args.text.expect("Clap ensures text is Some");
    let config = Config { text, size: args.size, level: args.level };
    generate_and_display_qr(&config)?;
    Ok(())
}

fn run_interactive_mode() -> Result<()> {
    println!("🚀 Welcome to makeqr - Interactive QR Code Generator!");
    println!("----------------------------------------------------\n");

    loop {
        let text = Text::new("Enter the text or URL for the QR code:")
            .prompt()?;

        let size = Select::new("Choose a size:", Size::value_variants().to_vec())
            .with_page_size(3)
            .prompt()?;

        let level = Select::new("Choose error correction level:", ErrorLevel::value_variants().to_vec())
            .with_page_size(4)
            .prompt()?;

        let config = Config { text, size, level };

        let should_generate = Confirm::new("Generate QR code with these settings?")
            .with_default(true)
            .prompt()?;

        if should_generate {
            generate_and_display_qr(&config)?;
        } else {
            println!("❌ Generation cancelled.\n");
            continue;
        }

        let another = Confirm::new("Generate another QR code?")
            .with_default(false)
            .prompt()?;

        if !another {
            println!("👋 Goodbye!");
            break;
        }
        
        println!("\n----------------------------------------------------\n");
    }

    Ok(())
}

struct Config {
    text: String,
    size: Size,
    level: ErrorLevel,
}

fn generate_and_display_qr(config: &Config) -> Result<()> {
    let ec_level = match config.level {
        ErrorLevel::L => qrcode::EcLevel::L,
        ErrorLevel::M => qrcode::EcLevel::M,
        ErrorLevel::Q => qrcode::EcLevel::Q,
        ErrorLevel::H => qrcode::EcLevel::H,
    };

    let code = QrCode::with_error_correction_level(&config.text, ec_level)?;

    let min_width = match config.size {
        Size::Small => 25,
        Size::Medium => 45,
        Size::Large => 65,
    };

    let qr_string = code
        .render::<unicode::Dense1x2>()
        .dark_color(unicode::Dense1x2::Light)
        .light_color(unicode::Dense1x2::Dark)
        .min_dimensions(min_width, min_width)
        .build();

    print!("\n");
    io::stdout().flush()?;
    println!("{}", qr_string);
    println!("✅ QR Code generated for: {}", config.text);
    println!("   Size: {:?}, Error Correction: {:?}", config.size, config.level);
    print!("\n");
    io::stdout().flush()?;

    Ok(())
}