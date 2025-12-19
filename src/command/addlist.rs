use crate::{
    model::wordlist::{Language, Type},
    util::bot::{Context, Error},
};
use mongodb::bson;

#[poise::command(slash_command, guild_only)]
pub async fn addlist(
    ctx: Context<'_>,
    #[description = "URL to a raw text file with words (one per line)"] url: String,
    #[description = "Language of the words"] language: Language,
    #[description = "Type of the words"] word_type: Type,
) -> Result<(), Error> {
    let allowed_guilds = vec![1250351665849172100, 1428989963009261600];
    let guild_id = ctx.guild_id().unwrap().get();

    if !allowed_guilds.contains(&guild_id) {
        ctx.say("This command is not available in this server.").await?;
        return Ok(());
    }

    let response = ctx.data().reqwest.get(&url).send().await;
    let res = match response {
        Ok(res) => res,
        Err(err) => {
            ctx.say(format!("Failed to fetch URL: {}", err)).await?;
            return Ok(());
        }
    };

    let is_json = url.ends_with(".json")
        || res
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .map_or(false, |h| {
                h.to_str().unwrap_or("").contains("application/json")
            });

    let text = res.text().await?;
    let words_to_add: Vec<String> = if is_json {
        match serde_json::from_str::<Vec<String>>(&text) {
            Ok(words) => words,
            Err(_) => text.lines().map(|s| s.trim().to_string()).collect(),
        }
    } else {
        text.lines().map(|s| s.trim().to_string()).collect()
    };

    let mut word_list = ctx.data().word_lists.get_list(&word_type).await;
    let mut new_words = Vec::new();
    let mut duplicate_words = Vec::new();

    for word in words_to_add {
        if word.is_empty() {
            continue;
        }
        if word_list.contains(&word) {
            duplicate_words.push(word);
        } else {
            new_words.push(word.clone());
            word_list.insert(word);
        }
    }

    if new_words.is_empty() {
        ctx.say(format!(
            "All words already exist in the `{:?}` `{:?}` wordlist or the list was empty.",
            language,
            word_type
        ))
        .await?;
        return Ok(())
    }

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
                    "list": { "$each": new_words.clone() }
                }
            },
        )
        .with_options(update_options)
        .await;

    match result {
        Ok(_) => {
            let mut response = format!(
                "Successfully added {} words to `{:?}` `{:?}` wordlist.\n",
                new_words.len(),
                language,
                word_type
            );
            if !duplicate_words.is_empty() {
                response.push_str(&format!("{} duplicate words found.", duplicate_words.len()));
            }
            ctx.say(response).await?;
        }
        Err(err) => {
            ctx.say(format!("Failed to add words: {}", err)).await?;
        }
    }

    Ok(())
}