use clap::Parser;

#[derive(Debug, Parser)]
#[command(name = "reditui", about = "Browse newest Reddit posts")]
pub struct Cli {
    #[arg(value_name = "SUBREDDIT")]
    subreddit: String,
    #[arg(short, long, default_value_t = 25)]
    limit: u16,
}

impl Cli {
    pub fn subreddit(&self) -> &str {
        &self.subreddit
    }

    pub fn limit(&self) -> u16 {
        self.limit
    }
}
