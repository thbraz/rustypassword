use clap::Parser;

#[derive(Parser)]
#[command(name = "Rusty Password", about = "Password Generator written in Rust")]
pub struct Args {
    #[arg(short, long)]
    pub length: usize,

    #[arg(short, long)]
    pub path: Option<String>,

    #[arg(short, long)]
    pub name: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn verify_cli() {
        Args::command().debug_assert();
    }

    #[test]
    fn parses_length() {
        let args = Args::try_parse_from(["rustypassword", "-l", "16"]).unwrap();
        assert_eq!(args.length, 16);

        let args = Args::try_parse_from(["rustypassword", "--length", "32"]).unwrap();
        assert_eq!(args.length, 32);
    }

    #[test]
    fn length_required() {
        assert!(Args::try_parse_from(["rustypassword"]).is_err());
    }
}
