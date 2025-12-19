use crate::config::messages::inform_member as message;
use crate::events::Event;
use poise::serenity_prelude::{CreateMessage, Http};
use serenity::model::guild::Guild;
use serenity::model::id::UserId;
use std::sync::Arc;
use tracing::{error, info};

impl Event {
    pub async fn inform_member(guild: &Guild, member: &UserId, http: Arc<Http>) {
        let user = match http.get_user(*member).await {
            Ok(user) => user,
            Err(e) => {
                error!(
                    guild_id = %guild.id,
                    user_id = %member,
                    "Failed to fetch user: {}",
                    e
                );
                return;
            }
        };

        if user.bot {
            info!(
                guild_id = %guild.id,
                user_id = %member,
                "Skipping DM to bot user"
            );
            return;
        }

        let message = message(guild.name.clone());
        if let Err(e) = member
            .dm(&http, CreateMessage::new().content(&message))
            .await
        {
            error!(
                guild_id = %guild.id,
                user_id = %member,
                "Failed to send DM to user: {}",
                e
            );
        } else {
            info!(
                guild_id = %guild.id,
                user_id = %member,
                "Successfully sent DM to user"
            );
        }
    }
}
