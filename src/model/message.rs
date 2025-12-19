use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Message {
    #[serde(rename = "_id")]
    id: ObjectId,
    sender: u64,
    channel: u64,
    content: String,
}
