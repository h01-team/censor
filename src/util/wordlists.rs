use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::model::wordlist::Type;

#[derive(Clone)]
pub struct WordLists {
    pub abuse: Arc<RwLock<HashSet<String>>>,
    pub adult_content: Arc<RwLock<HashSet<String>>>,
    pub controversial: Arc<RwLock<HashSet<String>>>,
    pub emoji: Arc<RwLock<HashSet<String>>>,
}

impl WordLists {
    pub fn new() -> Self {
        Self {
            abuse: Arc::new(RwLock::new(HashSet::new())),
            adult_content: Arc::new(RwLock::new(HashSet::new())),
            controversial: Arc::new(RwLock::new(HashSet::new())),
            emoji: Arc::new(RwLock::new(HashSet::new())),
        }
    }

    pub async fn set_list(&self, word_type: &Type, new_list: HashSet<String>) {
        match word_type {
            Type::Abuse => *self.abuse.write().await = new_list,
            Type::AdultContent => *self.adult_content.write().await = new_list,
            Type::Controversial => *self.controversial.write().await = new_list,
            Type::Emoji => *self.emoji.write().await = new_list,
        }
    }

    pub async fn get_list(&self, word_type: &Type) -> HashSet<String> {
        match word_type {
            Type::Abuse => self.abuse.read().await.clone(),
            Type::AdultContent => self.adult_content.read().await.clone(),
            Type::Controversial => self.controversial.read().await.clone(),
            Type::Emoji => self.emoji.read().await.clone(),
        }
    }
}
