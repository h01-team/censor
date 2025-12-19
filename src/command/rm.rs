use crate::{
    config::keys::admin_id,
    model::wordlist::{Language, Type},
    util::bot::{Context, Error},
};
use mongodb::bson;

#[poise::command(slash_command, guild_only)]
pub async fn rm(
    ctx: Context<'_>,
    #[description = "Word to remove"] word: String,
    #[description = "Language of the word"] language: Language,
    #[description = "Type of the word"] word_type: Type,
) -> Result<(), Error> {
    let allowed_guilds = vec![1250351665849172100, 1428989963009261600];
    let guild_id = ctx.guild_id().unwrap().get();

    if !allowed_guilds.contains(&guild_id) {
        ctx.say("This command is not available in this server.").await?;
        return Ok(());
    }

    let mut word_list = ctx.data().word_lists.get_list(&word_type).await;
    if !word_list.contains(&word) {
        ctx.say(format!(
            "Word `{}` does not exist in the `{:?}` `{:?}` wordlist.",
            word, language, word_type
        ))
        .await?;
        return Ok(());
    }

    word_list.remove(&word);
    ctx.data()
        .word_lists
        .set_list(&word_type, word_list.clone())
        .await;

    let result = ctx
        .data()
        .db
        .word_lists
        .update_one(
            mongodb::bson::doc! {
                "language": bson::to_bson(&language).unwrap(),
                "word_list_type": bson::to_bson(&word_type).unwrap()
            },
            mongodb::bson::doc! {
                "$pull": {
                    "list": word
                }
            },
        )
        .await;

    match result {
        Ok(_) => {
            ctx.say(format!(
                "Successfully removed word from `{:?}` `{:?}` wordlist.",
                language, word_type
            ))
            .await?;
        }
        Err(err) => {
            ctx.say(format!("Failed to remove word: {}", err)).await?;
        }
    }

    Ok(())
}
