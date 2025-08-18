use anyhow::{Context, Result};
use clap::Parser;
use colored::Colorize;
use std::io::{self, Read};

#[derive(Parser)]
struct Options {
    #[clap(default_value = "Hello")]
    /// What does the cat says
    message: String,
    //
    #[clap(short = 'd', long = "dead")]
    /// makes the cat dead
    dead: bool,
    //
    #[clap(short = 'f', long = "file")]
    catfile: Option<std::path::PathBuf>,
    #[clap(short = 'i', long = "stdin")]
    stdin: bool,
}
fn main() -> Result<()> {
    let options = Options::parse();
    let mut message = String::new();
    if options.stdin {
        io::stdin().read_to_string(&mut message)?;
    } else {
        message = options.message;
    }
    let eyes = if options.dead { "X" } else { "O" };

    // Check sounds
    if message.to_lowercase() == "woof"
        || message.to_lowercase() == "moom"
        || message.to_lowercase() == "Beei"
    {
        let no_face = r#"
      /////
     | o o |
     |  ^  |
     | '-' |
      \___/
    "#
        .red();
        let err_message = "A cat shouldn't make such sounds";

        eprintln!(
            "{} {}",
            err_message.white().underline().bold(),
            message.red().bold()
        );
        eprintln!("{}", no_face);
    } else {
        match &options.catfile {
            Some(path) => {
                let cat_template = std::fs::read_to_string(path)
                    .with_context(|| format!("Failed to read catfile {:?}", path))?;

                let eye = format!("{}", eyes.red().bold());
                let cat_picture = cat_template.replace("{eye}", &eye);
                println!("{}", message.bright_yellow().underline().on_purple());
                println!("{}", &cat_picture);
            }
            None => {
                // println!("{:?}", message.yellow().on_red().bold());  /* for debug print*/
                println!("{}", message.yellow().on_red().bold());
                println!(" \\");
                println!("  \\");
                println!("     /\\_/\\");
                println!("    ( {eyes} {eyes} )", eyes = eyes.bold().bright_green());
                println!("     =(I)=");
            }
        }
    }
    Ok(())
}
