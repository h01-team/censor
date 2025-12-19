use crate::model::channel::Moderation;
use dashmap::DashMap;
use serenity::model::id::ChannelId;
use std::sync::Arc;
use tokio::io::Result;

#[derive(Clone)]
pub struct Cache {
    pub owner: Arc<DashMap<u64, u64>>,
    pub channels: Arc<DashMap<u64, u8>>,
}

impl Cache {
    pub fn new() -> Self {
        Self {
            owner: Arc::new(DashMap::new()),
            channels: Arc::new(DashMap::new()),
        }
    }

    pub async fn get_channel(&self, channel_id: ChannelId) -> Result<Option<Moderation>> {
        Ok(self
            .channels
            .get(&channel_id.get())
            .map(|level| match *level {
                0 => Moderation::None,
                1 => Moderation::Minimal,
                2 => Moderation::Normal,
                3 => Moderation::Strict,
                _ => Moderation::None,
            }))
    }

    pub async fn set_channel(&self, channel_id: ChannelId, moderation: Moderation) {
        let m: u8 = match moderation {
            Moderation::None => 0,
            Moderation::Minimal => 1,
            Moderation::Normal => 2,
            Moderation::Strict => 3,
        };

        self.channels.insert(channel_id.get(), m);
    }

    pub async fn update_channel_key(
        &self,
        old_channel_id: ChannelId,
        new_channel_id: ChannelId,
    ) -> Result<()> {
        if let Some(value) = self.channels.remove(&old_channel_id.get()) {
            self.channels.insert(new_channel_id.get(), value.1);
        }
        Ok(())
    }
}
