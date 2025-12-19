use crate::model::wordlist::WordList;
use crate::model::{channel::Channel, server::Server};
use mongodb::{Collection, Database};

#[derive(Clone)]
pub struct Collections {
    pub servers: Collection<Server>,
    pub channels: Collection<Channel>,
    pub word_lists: Collection<WordList>,
}

impl Collections {
    pub fn new(db: &Database) -> Self {
        Self {
            servers: db.collection::<Server>("servers"),
            channels: db.collection::<Channel>("channels"),
            word_lists: db.collection::<WordList>("wordlists"),
        }
    }
}
