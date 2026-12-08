use reqwest::Client;
use std::time::Instant;
use clap::Parser;
use futures::future::join_all;


#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Name of the person to greet
    #[arg(short, long, num_args = 1..)]
    languages: Vec<String>,
}


async fn retrieve(client: &Client, language: &str) -> anyhow::Result<usize> {
    let now = Instant::now();

    let url = format!("https://net7212.rfc1149.net/wikipedia/{language}");
    let response = client.get(url).send().await?.error_for_status()?;
    let body = response.bytes().await?;

    println!("Number of bytes: {}", body.len());
    println!("Elapsed: {:.3} seconds", now.elapsed().as_secs_f64());

    Ok(body.len())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let client = Client::new();

    let requests = args
        .languages
        .iter()
        .map(|language| retrieve(&client, language));

    let results = join_all(requests).await;
    for (language, result) in args.languages.iter().zip(results) {
        println!("{language}: {} bytes", result?);
    }

    Ok(())
}