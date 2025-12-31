use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args{
    /// What to repeat.
    echo: String,

    /// Displays the echo without a new line. 
    #[arg(short, long)]
    noline: bool,

    /// How many times it is repeated.
    #[arg(short, long, default_value_t = 1)]
    count: u8,
    
}

fn main() {
    let args = Args::parse();
    for _ in 1..=args.count{
        if args.noline{
            print!("{}", &args.echo)
        } else {
            println!("{}", &args.echo)
        }
    }
}
