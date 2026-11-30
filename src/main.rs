use clap::Parser;
use rustypassword::cli::Args;
use rustypassword::password;

fn main() {
    let args = Args::parse();
    let mut rng = rand::rng();
    let password = password::generate(&mut rng, args.length);

    if let Some(path) = args.path {
        println!("Args: {} e {}", args.length, path)
    }

    println!("Password: {}", password);
}
