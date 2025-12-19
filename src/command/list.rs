use crate::{
    model::wordlist::{Language, Type},
    util::bot::{Context, Error},
};
use mongodb::bson;
use tracing::error;

#[poise::command(slash_command, guild_only)]
pub async fn list(
    ctx: Context<'_>,
    #[description = "Language of the wordlist"] language: Language,
    #[description = "Type of the wordlist"] word_type: Type,
) -> Result<(), Error> {
    let word_lists = ctx.data().db.word_lists.clone();

    let filter = bson::doc! {
        "language": bson::to_bson(&language)?,
        "word_list_type": bson::to_bson(&word_type)?,
    };

    let word_list = match word_lists.find_one(filter).await {
        Ok(Some(wl)) => wl,
        Ok(None) => {
            let _ = ctx
                .say(format!(
                    "No wordlist found for language `{:?}` and type `{:?}`.",
                    language, word_type
                ))
                .await;
            return Ok(());
        }
        Err(e) => {
            error!("Error fetching wordlist: {}", e);
            let _ = ctx
                .say("An error occurred while fetching the wordlist.")
                .await;
            return Err(Error::from(format!("Failed to fetch wordlist: {}", e)));
        }
    };

    let words: Vec<String> = word_list.list.into_iter().collect();

    if words.is_empty() {
        ctx.say(format!(
            "No words found in `{:?}` `{:?}` wordlist.",
            language,
            word_type,
        )).await?;
        return Ok(());
    }

    let mut messages = Vec::new();
    let mut current_message = String::new();

    for word in words {
        if current_message.len() + word.len() + 2 > 1900 { // 2 for ", "
            messages.push(current_message);
            current_message = String::new();
        }
        if !current_message.is_empty() {
            current_message.push_str(", ");
        }
        current_message.push_str(&word);
    }
    messages.push(current_message);

    for (i, message_chunk) in messages.iter().enumerate() {
        let part_str = if messages.len() > 1 {
            format!(" (part {}/{})", i + 1, messages.len())
        } else {
            String::new()
        };

        ctx.say(format!(
            "Words in `{:?}` `{:?}` wordlist{}:\n```\n{}\n```",
            language,
            word_type,
            part_str,
            message_chunk
        ))
        .await?;
    }

    Ok(())
}
