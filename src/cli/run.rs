use std::io;

use clap::Parser;
use reditui_infrastructure::{ApplicationContainer, RedditApiConfig};
use reditui_presentation::CompositionRoot;

use super::{arguments::Cli, oauth_callback::OAuthCallback};

pub struct CliRunner;

impl CliRunner {
    pub fn run() -> Result<(), Box<dyn std::error::Error>> {
        let cli = Cli::parse();
        let config = RedditApiConfig::new("https://www.reddit.com", "reditui/0.1.0");
        let container = ApplicationContainer::new(config);
        let container = if cli.login() {
            Self::authenticate(container, &cli)?
        } else {
            container
        };
        let application = CompositionRoot::compose(container);
        application.run(cli.subreddit().to_owned(), cli.limit())?;
        Ok(())
    }

    fn authenticate(
        container: ApplicationContainer,
        cli: &Cli,
    ) -> Result<ApplicationContainer, Box<dyn std::error::Error>> {
        let client_id = cli.client_id().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "--client-id is required when --login is used",
            )
        })?;
        let request = container.begin_authentication(client_id, cli.redirect_uri())?;
        println!(
            "Open this Reddit authorization URL in your browser:\n{}",
            request.url()
        );
        let callback = OAuthCallback::wait_for_redirect(request.redirect_uri())?;
        let session =
            container.complete_authentication(request, callback.code(), callback.state())?;
        println!("Authenticated as u/{}", session.username());
        Ok(container.with_authenticated_session(session.session()))
    }
}
