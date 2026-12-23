use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "agamotto",
    version = "1.0.0",
    about = "AGAMOTTO — The Eye of Agamotto: See beyond the ordinary",
    long_about = "AGAMOTTO is an open source intelligence platform that lets you discover\ndigital footprints across 500+ platforms. Username, email, domain, image, and more.",
    propagate_version = true,
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Hunt a username across 500+ platforms
    Username {
        /// Username to search
        username: String,

        /// Comma-separated categories (social,tech,gaming,...)
        #[arg(short, long)]
        categories: Option<String>,

        /// Include NSFW sites
        #[arg(long, default_value = "false")]
        nsfw: bool,

        /// Request timeout in seconds
        #[arg(short, long, default_value = "10")]
        timeout: u64,

        /// Max concurrent requests
        #[arg(long, default_value = "50")]
        concurrent: usize,

        /// HTTP/SOCKS5 proxy URL
        #[arg(long)]
        proxy: Option<String>,

        /// Output directory for reports
        #[arg(short, long)]
        output: Option<String>,

        /// Save JSON report
        #[arg(long, default_value = "false")]
        json: bool,

        /// Save CSV report
        #[arg(long, default_value = "false")]
        csv: bool,

        /// Also show sites where not found
        #[arg(long, default_value = "false")]
        not_found: bool,
    },

    /// Investigate an email address
    Email {
        email: String,

        #[arg(long, default_value = "false")]
        also_username: bool,

        #[arg(short, long, default_value = "10")]
        timeout: u64,
    },

    /// Look up a phone number
    Phone {
        number: String,

        #[arg(long, default_value = "US")]
        country: String,

        #[arg(short, long, default_value = "10")]
        timeout: u64,
    },

    /// Investigate a domain or IP
    Domain {
        target: String,

        #[arg(short, long, default_value = "10")]
        timeout: u64,

        #[arg(long, default_value = "false")]
        json: bool,

        #[arg(short, long)]
        output: Option<String>,
    },

    /// Search for a person by name
    Person {
        name: String,

        #[arg(short, long, default_value = "")]
        location: String,

        #[arg(long, default_value = "")]
        company: String,
    },

    /// Analyze an image with OSINT
    Image {
        /// Image URL or file path
        target: String,

        #[arg(long, default_value = "url")]
        mode: String,
    },

    /// Search Android developer/package
    Android {
        query: String,

        #[arg(long, default_value = "developer")]
        r#type: String,
    },

    /// Start the web UI server
    Serve {
        #[arg(short, long, default_value = "8080")]
        port: u16,

        #[arg(long, default_value = "0.0.0.0")]
        host: String,
    },
}
