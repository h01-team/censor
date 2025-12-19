use censor_bot::util::bot::Bot;
use censor_bot::util::logger::Logger;
use censor_bot::util::redis::Redis;
use clap::Parser;
use tracing::info;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(long)]
    trace: bool,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    Logger::init(args.trace);
    info!("Starting Censor Bot...");
    info!("Connecting to Redis...");
    let redis = Redis::new();
    info!("Connecting to Discord...");
    Bot::init(redis).await;
}
