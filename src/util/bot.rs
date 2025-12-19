use crate::util::cache::Cache;
use crate::util::collections::Collections;
use crate::util::handler::handler;
use crate::util::redis::Redis;
use crate::util::wordlists::WordLists;
use mongodb::{Client, Database};
use poise::serenity_prelude as serenity;
use reqwest::Client as ReqwestClient;

pub struct Bot {}

#[derive(Clone)]
pub struct Data {
    pub redis: Redis,
    pub mongo: Database,
    pub reqwest: ReqwestClient,
    pub cache: Cache,
    pub word_lists: WordLists,
    pub db: Collections,
}

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, Data, Error>;

impl Bot {
    pub async fn init(redis: Redis) {
        let mongo_uri = std::env::var("MONGO_URI").expect("missing MONGO_URI");
        let mongo_client = Client::with_uri_str(mongo_uri)
            .await
            .expect("Failed to connect to MongoDB");

        let mongo_db = mongo_client.database("censor");

        let reqwest_client = ReqwestClient::builder()
            .user_agent("Mozilla/5.0 (compatible; RustBot/1.0)")
            .build()
            .expect("Failed to initialized reqwest client");

        let token = std::env::var("CENSOR_DISCORD_TOKEN").expect("missing DISCORD_TOKEN");
        let intents = serenity::GatewayIntents::non_privileged()
            | serenity::GatewayIntents::GUILD_MEMBERS
            | serenity::GatewayIntents::MESSAGE_CONTENT;

        #[allow(unused_mut)]
        let mut commands = vec![
            crate::command::add::add(),
            crate::command::addlist::addlist(),
            crate::command::list::list(),
            crate::command::rm::rm(),
            crate::command::moderation::moderation(),
        ];

        let framework = poise::Framework::builder()
            .options(poise::FrameworkOptions {
                commands,
                event_handler: |ctx, event, framework, data| {
                    Box::pin(handler(ctx, event, framework, data))
                },
                ..Default::default()
            })
            .setup(|ctx, _ready, framework| {
                Box::pin(async move {
                    poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                    let data = Data {
                        redis,
                        db: Collections::new(&mongo_db),
                        mongo: mongo_db,
                        reqwest: reqwest_client,
                        cache: Cache::new(),
                        word_lists: WordLists::new(),
                    };
                    Ok(data)
                })
            })
            .build();

        let mut client = serenity::ClientBuilder::new(token, intents)
            .framework(framework)
            .await
            .expect("Error creating client");

        if let Err(why) = client.start().await {
            println!("Client error: {:?}", why);
        }
    }
}
