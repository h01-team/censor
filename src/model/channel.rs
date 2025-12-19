use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

#[serde_as]
#[derive(Serialize, Deserialize)]
pub struct Channel {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde_as(as = "DisplayFromStr")]
    pub channel_id: u64,
    pub name: String,
    pub moderation: Moderation,
}

#[derive(Serialize, Deserialize, PartialEq, poise::ChoiceParameter, Debug, Clone)]
pub enum Moderation {
    None,
    Minimal,
    Normal,
    Strict,
}

impl Channel {
    pub fn new(channel_id: u64, name: String, moderation: Moderation) -> Self {
        Self {
            id: ObjectId::new(),
            channel_id,
            name,
            moderation,
        }
    }
}
