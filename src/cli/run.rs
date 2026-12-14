use clap::Parser;
use reditui_infrastructure::{ApplicationContainer, RedditApiConfig};
use reditui_presentation::CompositionRoot;

use super::arguments::Cli;

pub struct CliRunner;

impl CliRunner {
    pub fn run() -> Result<(), Box<dyn std::error::Error>> {
        let cli = Cli::parse();
        let config = RedditApiConfig::new("https://www.reddit.com", "reditui/0.1.0");
        let container = ApplicationContainer::new(config);
        let application = CompositionRoot::compose(container);
        application.run(cli.subreddit().to_owned(), cli.limit())?;
        Ok(())
    }
}
