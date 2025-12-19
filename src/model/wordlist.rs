use std::collections::HashSet;

use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct WordList {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    pub word_list_type: Type,
    pub language: Language,
    pub list: HashSet<String>,
}

#[derive(Serialize, Deserialize, poise::ChoiceParameter, Debug)]
pub enum Type {
    Abuse,
    AdultContent,
    Controversial,
    Emoji,
}

#[derive(Serialize, Deserialize, poise::ChoiceParameter, Debug)]
pub enum Language {
    Hindi,
    English,
}
