use std::io;

use clap::Parser;

use dkg::{args::Args, cli::cli};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let mut reader = Box::new(io::stdin().lock());
    let mut logger = io::stdout();

    if args.ciphersuite == "ed448" {
        cli::<frost_ed448::Ed448Shake256>(&mut reader, &mut logger)?;
    } else {
        panic!("invalid ciphersuite");
    }

    Ok(())
}
