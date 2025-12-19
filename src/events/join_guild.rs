use crate::events::Event;
use crate::model::server::Server;
use crate::util::bot::Data;
use mongodb::bson::doc;
use serenity::model::channel::ChannelType;
use serenity::model::guild::Guild;
use tracing::{error, info};

impl Event {
    pub async fn join_guild(data: &Data, guild: &Guild, is_new: &Option<bool>) {
        let guild_id = guild.id.get();
        info!(is_new, "GuildCreate: {} )", guild.name);

        let servers = data.db.servers.clone();
        let channels_col = data.db.channels.clone();
        let cache = data.cache.clone();

        let guild_name = guild.name.clone();
        let icon = guild.icon.clone();
        let banner = guild.banner.clone();
        let owner_id = guild.owner_id.get();
        let channels_map = guild.channels.clone();
        let servers_cache = data.cache.owner.clone();

        servers_cache.insert(guild.owner_id.get(), guild.id.get());

        tokio::spawn(async move {
            let server = Server::new(guild_id, guild_name, icon, banner, owner_id);
            let update_options = mongodb::options::UpdateOptions::builder()
                .upsert(true)
                .build();

            let mut doc = mongodb::bson::to_document(&server).unwrap();
            doc.remove("_id");

            if let Err(e) = servers
                .update_one(
                    doc! { "guild_id": guild_id.to_string() },
                    doc! { "$set": doc },
                )
                .with_options(update_options)
                .await
            {
                error!("GuildCreate upsert failed for {}: {}", guild_id, e);
            }

            for (cid, ch) in channels_map {
                if !matches!(
                    ch.kind,
                    ChannelType::Text | ChannelType::Voice | ChannelType::Forum
                ) {
                    continue;
                }

                if let Err(e) = channels_col
                    .update_one(
                        doc! { "channel_id": cid.get().to_string() },
                        doc! { "$setOnInsert": {
                            "channel_id": cid.get().to_string(),
                            "name": &ch.name,
                            "moderation": "None"
                        }},
                    )
                    .with_options(
                        mongodb::options::UpdateOptions::builder()
                            .upsert(true)
                            .build(),
                    )
                    .await
                {
                    error!("Failed to upsert channel {}: {}", cid.get(), e);
                }

                {
                    let channels_cache = cache.channels.clone();
                    channels_cache.insert(cid.get(), 2);
                }
            }

            info!("✅ Cached new guild: {}", guild_id);
        });
    }
}
