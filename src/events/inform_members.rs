use crate::config::messages::inform_member;
use crate::events::Event;
use poise::serenity_prelude::{CreateMessage, Http};
use serenity::model::guild::Guild;
use std::sync::Arc;
use std::time::Duration;
use tokio::time;
use tracing::{error, info, warn};

impl Event {
    pub async fn inform_members(guild: &Guild, http: Arc<Http>) {
        let members = &guild.members;
        if members.is_empty() {
            warn!(
                guild_id = %guild.id,
                "No members found in guild; skipping DMs"
            );
            return;
        }

        info!(guild_id = %guild.id, "Informing {} members", members.len());

        let guild_name = guild.name.clone();
        let message = inform_member(guild_name);

        for (id, member) in members {
            if member.user.bot {
                info!(
                    guild_id = %guild.id,
                    user_id = %id,
                    "Skipping DM to bot user"
                );
                continue;
            }

            if let Err(e) = id.dm(&http, CreateMessage::new().content(&message)).await {
                error!(
                    guild_id = %guild.id,
                    user_id = %id,
                    "Failed to send DM to user: {}",
                    e
                );
            } else {
                info!(
                    guild_id = %guild.id,
                    user_id = %id,
                    "Successfully sent DM to user"
                );
            }

            time::sleep(Duration::from_millis(500)).await;
        }
    }
}
