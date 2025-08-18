use clap::Parser;
#[derive(Parser)]
struct Options {
    #[clap(default_value = "Hello")]
    /// What does the cat says
    message: String,
    #[clap(short = 'd', long = "dead")]
    /// makes the cat dead
    dead: bool,
}
fn main() {
    let options = Options::parse();
    let message = options.message;

    let eyes = if options.dead { "X" } else { "O" };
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
    "#;

        eprintln!("A cat shouldn't make such sounds {}", message);
        eprintln!("{}", no_face);
    }
    else {
        println!("{:?}", message);
        println!(" \\");
        println!("  \\");
        println!("     /\\_/\\");
        println!("    ( {eyes} {eyes} )");
        println!("     =(I)=");
    }


}
