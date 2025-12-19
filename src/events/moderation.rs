use crate::config::keys::message_key;
use crate::events::Event;
use crate::model::channel::{Channel, Moderation};
use crate::model::message;
use crate::util::bot::Data;
use censor::{Sex, Standard, Zealous};
use poise::serenity_prelude::Http;
use redis::AsyncCommands;
use serenity::model::channel::Message;
use serenity::model::channel::{Channel as SerenityChannel, GuildChannel};
use std::sync::Arc;
use tracing::{error, warn};

impl Event {
    pub async fn moderation(data: &Data, http: Arc<Http>, message: &Message) {
        let channel_id = message.channel_id;

        let level = match data.cache.get_channel(channel_id).await {
            Ok(Some(l)) => l,
            Ok(None) => match http.get_channel(channel_id).await {
                Ok(SerenityChannel::Guild(gc)) => {
                    let name = gc.name.clone();
                    let new_channel = Channel::new(channel_id.get(), name, Moderation::Normal);
                    let channels_col = data.db.channels.clone();
                    match channels_col.insert_one(new_channel).await {
                        Ok(_) => {
                            data.cache.set_channel(channel_id, Moderation::Normal).await;
                            Moderation::Normal
                        }
                        Err(e) => {
                            warn!(
                                "Failed to insert new channel {} into DB: {}",
                                channel_id.get(),
                                e
                            );
                            Moderation::None
                        }
                    }
                }
                _ => {
                    warn!(
                        "Failed to fetch channel {} for moderation setup",
                        channel_id.get()
                    );
                    Moderation::None
                }
            },
            Err(e) => {
                warn!(
                    "Error getting channel moderation level for {}: {:?}",
                    channel_id.get(),
                    e
                );
                Moderation::None
            }
        };

        if level == Moderation::None {
            return;
        }

        let abuse_word_list = data.word_lists.abuse.read().await;
        let adult_word_list = data.word_lists.adult_content.read().await;
        let controversial_word_list = data.word_lists.controversial.read().await;
        let emoji_word_list = data.word_lists.emoji.read().await;

        let censor = match level {
            Moderation::Minimal => Standard + Sex + censor::Custom(abuse_word_list.clone()),
            Moderation::Normal => {
                Standard
                    + Sex
                    + censor::Custom(abuse_word_list.clone())
                    + censor::Custom(adult_word_list.clone())
                    + censor::Custom(controversial_word_list.clone())
                    + censor::Custom(emoji_word_list.clone())
            }
            Moderation::Strict => {
                Standard
                    + Sex
                    + Zealous
                    + censor::Custom(abuse_word_list.clone())
                    + censor::Custom(adult_word_list.clone())
                    + censor::Custom(controversial_word_list.clone())
                    + censor::Custom(emoji_word_list.clone())
            }
            Moderation::None => unreachable!(),
        };

        if censor.check(&message.content) {
            if let Err(e) = message.delete(&http).await {
                warn!(
                    "Could not delete message from {}: {}",
                    message.author.name, e
                );
            }

            let warning_message = format!(
                "⚠️ <@{}> Your message was deleted because it violated our moderation policy. \
                 Please avoid using explicit or inappropriate language.",
                message.author.id.get()
            );
            if let Err(e) = http
                .send_message(
                    message.channel_id,
                    Vec::new(),
                    &serde_json::json!({
                        "content": warning_message
                    }),
                )
                .await
            {
                warn!(
                    "Could not send warning message to channel {}: {}",
                    message.channel_id, e
                );
            }
        } else {
            let mut conn = data.redis.get_connection().await;
            let key = message_key(message.author.id.get());
            let content = message.content.clone();
            match &conn.set::<_, _, ()>(key, content).await {
                Ok(_) => {}
                Err(_) => {
                    error!("Failed to add message to redis")
                }
            }
        }
    }
}
