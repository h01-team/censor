use crate::events::Event;
use crate::model::channel::{Channel, Moderation};
use crate::model::server::Server;
use crate::util::bot::Data;
use crate::util::cache::Cache;
use mongodb::Collection;
use mongodb::bson::doc;
use serenity::all::{ImageHash, UnavailableGuild};
use serenity::client::Context;
use serenity::model::channel::ChannelType;
use serenity::model::id::GuildId;
use std::sync::Arc;
use tracing::{error, info, warn};

impl Event {
    pub async fn init_guild_cache(guilds: Vec<UnavailableGuild>, data: &Data, ctx: &Context) {
        Self::cache_owners(&guilds, data, ctx).await;

        info!("✅ Cached owners, starting guild sync...");

        for guild_status in guilds {
            if let Some(guild) = guild_status.id.to_guild_cached(ctx) {
                let guild_id = guild.id.get();
                let guild_name = guild.name.clone();
                let icon = guild.icon.clone();
                let banner = guild.banner.clone();
                let owner_id = guild.owner_id.get();

                let servers = data.db.servers.clone();
                let channels_col = data.db.channels.clone();
                let cache = data.cache.clone();
                let ctx = Arc::new(ctx.clone());

                tokio::spawn({
                    let ctx = ctx.clone();
                    async move {
                        if let Err(e) = Self::sync_server_to_db(
                            servers.clone(),
                            guild_id,
                            guild_name.clone(),
                            icon.clone(),
                            banner.clone(),
                            owner_id,
                        )
                        .await
                        {
                            error!("Failed to sync server {}: {}", guild_id, e);
                            return;
                        }

                        if let Err(e) = Self::sync_channels_to_db_and_cache(
                            guild_status.id,
                            &ctx,
                            channels_col.clone(),
                            cache.clone(),
                        )
                        .await
                        {
                            error!("Failed to sync channels for {}: {}", guild_id, e);
                        } else {
                            info!("✅ Synced guild {} and its channels", guild_id);
                        }
                    }
                });
            } else {
                warn!(
                    "Guild {} not found in cache (might be unavailable)",
                    guild_status.id
                );
            }
        }
    }

    async fn cache_owners(guilds: &[UnavailableGuild], data: &Data, ctx: &Context) {
        let owners_cache = data.cache.owner.clone();

        for guild_status in guilds {
            if let Some(guild) = guild_status.id.to_guild_cached(ctx) {
                owners_cache.insert(guild.owner_id.get(), guild.id.get());
            }
        }

        info!("✅ Cached {} guild owners.", owners_cache.len());
    }

    async fn sync_server_to_db(
        servers: Collection<Server>,
        guild_id: u64,
        guild_name: String,
        icon: Option<ImageHash>,
        banner: Option<String>,
        owner_id: u64,
    ) -> mongodb::error::Result<()> {
        let server = Server::new(guild_id, guild_name, icon, banner, owner_id);
        let update_options = mongodb::options::UpdateOptions::builder()
            .upsert(true)
            .build();

        let mut doc = mongodb::bson::to_document(&server).unwrap();
        doc.remove("_id");

        servers
            .update_one(
                doc! { "guild_id": guild_id.to_string() },
                doc! { "$set": doc },
            )
            .with_options(update_options)
            .await?;

        info!("Synced guild {} to DB", guild_id);
        Ok(())
    }

    async fn sync_channels_to_db_and_cache(
        guild_id: GuildId,
        ctx: &Context,
        channels_col: Collection<Channel>,
        cache: Cache,
    ) -> Result<(), String> {
        let channels = guild_id
            .channels(ctx)
            .await
            .map_err(|e| format!("Failed to fetch channels: {}", e))?;

        let cache_channels = cache.channels.clone();

        for (cid, ch) in channels {
            if !matches!(
                ch.kind,
                ChannelType::Text | ChannelType::Voice | ChannelType::Forum
            ) {
                continue;
            }

            let channel_id = cid.get();
            let filter = doc! { "channel_id": channel_id.to_string() };

            match channels_col.find_one(filter.clone()).await {
                Ok(Some(existing)) => {
                    let level = match existing.moderation {
                        Moderation::None => 0,
                        Moderation::Minimal => 1,
                        Moderation::Normal => 2,
                        Moderation::Strict => 3,
                    };
                    cache_channels.insert(channel_id, level);
                }
                Ok(None) => {
                    let new_channel = Channel::new(channel_id, ch.name.clone(), Moderation::Normal);
                    if let Err(e) = channels_col.insert_one(new_channel).await {
                        error!("Failed to insert new channel {}: {}", channel_id, e);
                    } else {
                        cache_channels.insert(channel_id, 2);
                    }
                }
                Err(e) => {
                    error!("MongoDB error fetching channel {}: {}", channel_id, e);
                }
            }
        }

        info!(
            "✅ Cached {} channels for guild {}",
            cache_channels.len(),
            guild_id
        );
        Ok(())
    }
}
