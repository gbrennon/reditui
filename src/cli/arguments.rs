use clap::Parser;

#[derive(Debug, Parser)]
#[command(name = "reditui", about = "Browse newest Reddit posts")]
pub struct Cli {
    #[arg(value_name = "SUBREDDIT")]
    subreddit: String,
    #[arg(short, long, default_value_t = 25)]
    limit: u16,
    #[arg(long, help = "Authenticate with Reddit before browsing")]
    login: bool,
    #[arg(long, requires = "login", value_name = "CLIENT_ID")]
    client_id: Option<String>,
    #[arg(long, default_value = "http://127.0.0.1:8765/callback")]
    redirect_uri: String,
}

impl Cli {
    pub fn subreddit(&self) -> &str {
        &self.subreddit
    }

    pub fn limit(&self) -> u16 {
        self.limit
    }

    pub fn login(&self) -> bool {
        self.login
    }

    pub fn client_id(&self) -> Option<&str> {
        self.client_id.as_deref()
    }

    pub fn redirect_uri(&self) -> &str {
        &self.redirect_uri
    }
}
