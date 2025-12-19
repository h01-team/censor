use crate::{
    model::wordlist::{Language, Type},
    util::bot::{Context, Error},
};
use mongodb::bson;

#[poise::command(slash_command, guild_only)]
pub async fn add(
    ctx: Context<'_>,
    #[description = "Word to add"] word: String,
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
    if word_list.contains(&word) {
        ctx.say(format!(
            "Word `{}` already exists in the `{:?}` `{:?}` wordlist.",
            word, language, word_type
        ))
        .await?;
        return Ok(());
    }

    word_list.insert(word.clone());
    ctx.data().word_lists.set_list(&word_type, word_list).await;
    let update_options = mongodb::options::UpdateOptions::builder()
        .upsert(true)
        .build();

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
                "$addToSet": {
                    "list": word
                }
            },
        )
        .with_options(update_options)
        .await;

    match result {
        Ok(_) => {
            ctx.say(format!(
                "Successfully added word to `{:?}` `{:?}` wordlist.",
                language, word_type
            ))
            .await?;
        }
        Err(err) => {
            ctx.say(format!("Failed to add word: {}", err)).await?;
        }
    }

    Ok(())
}
