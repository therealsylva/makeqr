# makeqr 🚀

A simple and interactive QR code generator written in Rust. Generate QR codes directly from the command line with customizable size and error correction levels.

## Features ✨

- **Interactive Mode**: User-friendly interface with prompts for generating QR codes
- **Direct Mode**: Command-line arguments for quick QR code generation
- **Customizable Size**: Choose from Small, Medium, or Large QR codes
- **Error Correction Levels**: Select from L, M, Q, or H error correction levels
- **Terminal Display**: QR codes rendered directly in the terminal using Unicode characters

## Installation 🔧

First, make sure you have Rust and Cargo installed on your system. Then:

```bash
# Clone the repository
git clone https://github.com/yourusername/makeqr.git
cd makeqr

# Build the project
cargo build --release

# Run the application
cargo run
```

## Usage 🚀

### Interactive Mode
Simply run the application without any arguments to enter interactive mode:
```bash
cargo run
```

This will guide you through a series of prompts to create your QR code.

### Direct Mode
Generate QR codes directly from command line arguments:
```bash
cargo run -- "Your text or URL here"
```

#### Options:
- `-s, --size <SIZE>`: Set QR code size (small, medium, large) - defaults to medium
- `-l, --level <LEVEL>`: Set error correction level (L, M, Q, H) - defaults to M

Example:
```bash
cargo run -- "https://example.com" --size large --level H
```

## Dependencies 📚

This project uses the following Rust crates:
- `qrcode`: For generating QR codes
- `clap`: For command-line argument parsing
- `inquire`: For interactive prompts
- `anyhow`: For error handling

## License 📄

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Contributing 🤝

Feel free to open issues or submit pull requests if you'd like to contribute to this project!