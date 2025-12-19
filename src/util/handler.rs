use crate::events::Event;
use crate::util::bot::{Data, Error};
use poise::serenity_prelude as serenity;
use tracing::info;

pub async fn handler(
    ctx: &serenity::Context,
    event: &serenity::FullEvent,
    _framework: poise::FrameworkContext<'_, Data, Error>,
    data: &Data,
) -> Result<(), Error> {
    match event {
        serenity::FullEvent::Ready { data_about_bot } => {
            info!(
                "{} is ready! Caching servers and channels...",
                data_about_bot.user.name
            );

            Event::init_guild_cache(data_about_bot.clone().guilds, data, ctx).await;
            Event::init_word_lists(data).await;
        }
        serenity::FullEvent::GuildCreate { guild, is_new } => {
            if *is_new == Some(true) {
                Event::join_guild(data, guild, is_new).await;
                Event::inform_members(guild, ctx.http.clone()).await;
                Event::thanks(guild, ctx.http.clone()).await;
            }
        }
        serenity::FullEvent::Message { new_message } => {
            Event::moderation(data, ctx.http.clone(), new_message).await;
        }
        _ => {}
    }

    Ok(())
}
