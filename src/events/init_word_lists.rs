use crate::events::Event;
use crate::util::bot::Data;
use futures::StreamExt;
use mongodb::bson::doc;
use std::collections::HashSet;
use std::sync::Arc;
use tracing::{error, info};

impl Event {
    pub async fn init_word_lists(data: &Data) {
        let db = data.db.word_lists.clone();

        let abuse_arc = Arc::clone(&data.word_lists.abuse);
        let adult_arc = Arc::clone(&data.word_lists.adult_content);
        let controversial_arc = Arc::clone(&data.word_lists.controversial);
        let emoji_arc = Arc::clone(&data.word_lists.emoji);

        tokio::spawn(async move {
            info!("Fetching all word lists from MongoDB...");

            let mut cursor = match db.find(doc! {}).await {
                Ok(cursor) => cursor,
                Err(e) => {
                    error!("Failed to fetch word lists: {}", e);
                    return;
                }
            };

            let mut abuse_set = HashSet::new();
            let mut adult_set = HashSet::new();
            let mut controversial_set = HashSet::new();
            let mut emoji_set = HashSet::new();

            while let Some(Ok(wordlist)) = cursor.next().await {
                match wordlist.word_list_type {
                    crate::model::wordlist::Type::Abuse => {
                        abuse_set.extend(wordlist.list);
                    }
                    crate::model::wordlist::Type::AdultContent => {
                        adult_set.extend(wordlist.list);
                    }
                    crate::model::wordlist::Type::Controversial => {
                        controversial_set.extend(wordlist.list);
                    }
                    crate::model::wordlist::Type::Emoji => {
                        emoji_set.extend(wordlist.list);
                    }
                }
            }

            {
                let mut abuse = abuse_arc.write().await;
                let mut adult = adult_arc.write().await;
                let mut controversial = controversial_arc.write().await;
                let mut emoji = emoji_arc.write().await;

                abuse.extend(abuse_set);
                adult.extend(adult_set);
                controversial.extend(controversial_set);
                emoji.extend(emoji_set);
            }

            {
                let abuse_len = abuse_arc.read().await.len();
                let adult_len = adult_arc.read().await.len();
                let controversial_len = controversial_arc.read().await.len();
                let emoji_len = emoji_arc.read().await.len();

                info!(
                    "✅ Cached word lists: abuse({}), adult({}), controversial({}), emoji({})",
                    abuse_len, adult_len, controversial_len, emoji_len
                );
            }
        });
    }
}
