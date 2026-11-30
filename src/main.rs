use clap::Parser;
use rustypassword::cli::Args;
use rustypassword::password;
use rustypassword::writer;

fn main() {
    let args = Args::parse();
    let mut rng = rand::rng();
    let password = password::generate(&mut rng, args.length);

    if let Some(path) = args.path {
        writer::write_password(path, &password);
    }

    println!("Password: {}", password);
}
