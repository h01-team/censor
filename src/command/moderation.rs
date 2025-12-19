use crate::{
    model::channel::Moderation,
    util::bot::{Context, Error},
};

#[poise::command(slash_command, guild_only)]
pub async fn moderation(
    ctx: Context<'_>,
    #[description = "Moderation level"] level: Moderation,
) -> Result<(), Error> {
    let guild_id = ctx
        .guild_id()
        .expect("guild_only ensures this is always Some");

    let member = guild_id
        .member(ctx.serenity_context(), ctx.author().id)
        .await?;

    let guild = guild_id.to_partial_guild(ctx.serenity_context()).await?;

    #[allow(deprecated)]
    if !member.permissions(ctx.serenity_context())?.administrator() {{
        ctx.say("You are not authorized to use this command.")
            .await?;
        return Ok(());
    }}

    let channel_id = ctx.channel_id();
    let mut moderation = match ctx.data().cache.get_channel(channel_id).await {
        Ok(Some(moderation)) => moderation,
        Ok(None) => Moderation::Normal,
        Err(_) => panic!("Error in fetching the channel from the cache"),
    };

    if moderation == level {
        ctx.say(format!(
            "Moderation level for this channel is already set to `{:?}`.",
            level
        ))
        .await?;
        return Ok(());
    }

    moderation = level.clone();
    ctx.data().cache.set_channel(channel_id, moderation).await;

    let result = ctx
        .data()
        .db
        .channels
        .update_one(
            mongodb::bson::doc! {
                "channel_id": channel_id.get() as i64
            },
            mongodb::bson::doc! {
                "$set": {
                    "moderation": mongodb::bson::to_bson(&level).unwrap()
                }
            },
        )
        .await;

    match result {
        Ok(_) => {
            ctx.say(format!(
                "Successfully set moderation level to `{:?}` for this channel.",
                level
            ))
            .await?;
        }
        Err(err) => {
            ctx.say(format!("Failed to set moderation level: {}", err))
                .await?;
        }
    }

    Ok(())
}
