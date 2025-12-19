use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};
use serenity::model::misc::ImageHash;

#[serde_as]
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Server {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde_as(as = "DisplayFromStr")]
    pub guild_id: u64,
    pub name: String,
    pub icon: Option<ImageHash>,
    pub banner: Option<String>,
    #[serde_as(as = "DisplayFromStr")]
    pub owner_id: u64,
}

impl Server {
    pub fn new(
        guild_id: u64,
        name: String,
        icon: Option<ImageHash>,
        banner: Option<String>,
        owner_id: u64,
    ) -> Self {
        Self {
            id: ObjectId::new(),
            guild_id,
            name,
            icon,
            banner,
            owner_id,
        }
    }
}
