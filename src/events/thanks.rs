use crate::config::messages::thanks_for_installation;
use crate::events::Event;
use poise::serenity_prelude::{CreateMessage, Http};
use serenity::model::guild::Guild;
use std::sync::Arc;

impl Event {
    pub async fn thanks(guild: &Guild, http: Arc<Http>) {
        let owner_id = guild.owner_id;

        let message = thanks_for_installation(guild.name.clone());
        owner_id
            .dm(&http, CreateMessage::new().content(message))
            .await
            .unwrap();
    }
}
