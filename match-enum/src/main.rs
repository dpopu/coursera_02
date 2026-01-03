use std::fs::File;

#[derive(Debug, Clone, PartialEq)]
enum FileSize {
    Bytes(u64),
    Kilobytes(f64),
    Megabytes(f64),
    Gigabytes(f64),
}

impl FileSize {
    fn new(size: f64, unit: &str) -> Self{
        match unit {
            "B" | "bytes" => {
                if fits_u64_exact(size) {
                    FileSize::Bytes(size as u64)
                } else {
                    panic!("Size {} is not a valid u64", size);
                }
            },
            "kB" | "KB" | "kilobytes" =>
                FileSize::Kilobytes(size),
            "MB" | "megabytes" =>
                FileSize::Megabytes(size),
            "GB" | "gigabytes" =>
                FileSize::Gigabytes(size),
            _ => panic!("Transmited unit <{}> is not supported", unit),
        }
    }

    fn size_in_bytes(&self) -> u64 {
        match *self {
            FileSize::Bytes(b) => b,
            FileSize::Kilobytes(kb) => (kb * 1000.0) as u64,
            FileSize::Megabytes(mb) => (mb * 1_000_000.0) as u64,
            FileSize::Gigabytes(gb) => (gb * 1_000_000_000.0) as u64,
        }
    }
    fn size_in_kilobytes(&self) -> f64 {
        match *self {
            FileSize::Bytes(b) => b as f64 / 1000.0,
            FileSize::Kilobytes(kb) => kb,
            FileSize::Megabytes(mb) => mb * 1000.0,
            FileSize::Gigabytes(gb) => gb * 1_000_000.0,
        }
    }
    fn size_in_megabytes(&self) -> f64 {
        match *self {
            FileSize::Bytes(b) => b as f64 / 1_000_000.0,
            FileSize::Kilobytes(kb) => kb / 1000.0,
            FileSize::Megabytes(mb) => mb,
            FileSize::Gigabytes(gb) => gb * 1000.0,
        }
    }
    fn size_in_gigabytes(&self) -> f64 {
        match *self {
            FileSize::Bytes(b) => b as f64 / 1_000_000_000.0,
            FileSize::Kilobytes(kb) => kb / 1_000_000.0,
            FileSize::Megabytes(mb) => mb / 1000.0,
            FileSize::Gigabytes(gb) => gb,
        }
    }
}

fn format_size(size: u64) -> String {
    let filesize = match size {
        0..=999 => FileSize::Bytes(size),
        1000..=999_999 => FileSize::Kilobytes(size as f64 / 1000.0),
        1_000_000..=999_999_999 => FileSize::Megabytes(size as f64 / 1_000_000.0),
        _ => FileSize::Gigabytes(size as f64 / 1_000_000_000.0),
    };

    match filesize {
        FileSize::Bytes(bytes) => format!("{} bytes", bytes),
        FileSize::Kilobytes(kb) => format!("{:.2} KB", kb),
        FileSize::Megabytes(mb) => format!("{:.2} MB", mb),
        FileSize::Gigabytes(gb) => format!("{:.2} GB", gb),
    }
}

#[derive(Debug)]
struct MultipleSizeUnits{
    bytes: u64,
    kilobytes: f64,
    megabytes: f64,
    gigabytes: f64,
}

impl MultipleSizeUnits{
    fn new(file_size: &FileSize) -> Self{
        Self{
            bytes: file_size.size_in_bytes(),
            kilobytes: file_size.size_in_kilobytes(),
            megabytes: file_size.size_in_megabytes(),
            gigabytes: file_size.size_in_gigabytes(),
        }
    }
}

fn format_size_bytes(size: u64) -> FileSize {
    match size {
        0..=999 => FileSize::Bytes(size),
        1000..=999_999 => FileSize::Kilobytes(size as f64 / 1000.0),
        1_000_000..=999_999_999 => FileSize::Megabytes(size as f64 / 1_000_000.0),
        _ => FileSize::Gigabytes(size as f64 / 1_000_000_000.0),
    }
}

fn parse_size_and_type(size_str: &str) -> FileSize {

    let parts: Vec<&str> = size_str.split_whitespace().collect();
    if parts.len() != 2 {
        panic!("Invalid size format. Expected format: '<number> <unit>'");
    }

    let size: Result<f64, std::num::ParseFloatError> = parts[0].parse::<f64>();

    if size.is_err() {
        panic!("Invalid float number format: {}", parts[0]);
    }

    FileSize::new(size.unwrap(), parts[1])
}

fn fits_u64_exact(x: f64) -> bool {
     x.is_finite()
     && x >= 0.0
     && x <= u64::MAX as f64
     && x.fract() == 0.0
}

fn main() {

    let args: Vec<String> = std::env::args().collect();
    let args_len: usize = args.len();

    if args_len !=2 {
        println!("Nr of calling parameters is {}.", args_len);
        if cfg!(panic = "abort") {
            println!("Nr of calling parameters is {}. Expected 2. Aborting execution.", args_len);
            std::process::abort();// use abort so that in case of debug to be able to see the state at this point
            // std::process::exit(2); // this line is useless. The exit code will be the one triggered by panic with abort
        }
    }

    let file_size: FileSize = parse_size_and_type(&args[1]);

    println!("Parsed size: {:?}", file_size);

    println!("Sizes: {:?}", MultipleSizeUnits::new(&file_size));

    let result = format_size(6888837399);
    println!("{}", result)
}
