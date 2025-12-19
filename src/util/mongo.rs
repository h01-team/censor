use async_trait::async_trait;
use mongodb::bson::{doc, oid::ObjectId};
use mongodb::results::InsertOneResult;
use mongodb::{
    Collection, Cursor,
    results::{DeleteResult, UpdateResult},
};
use serde::{Deserialize, Serialize};

#[async_trait]
pub trait Mongo: Serialize + for<'de> Deserialize<'de> + Unpin + Send + Sync {
    fn id(&self) -> &Option<ObjectId>;

    async fn find(id: &ObjectId, col: &Collection<Self>) -> mongodb::error::Result<Option<Self>> {
        col.find_one(doc! {"_id": id}).await
    }

    async fn find_all(col: &Collection<Self>) -> mongodb::error::Result<Cursor<Self>> {
        col.find(doc! {}).await
    }

    async fn insert(&self, col: Collection<Self>) -> mongodb::error::Result<InsertOneResult> {
        col.insert_one(self).await
    }

    async fn delete(&self, col: &Collection<Self>) -> mongodb::error::Result<DeleteResult> {
        col.delete_one(doc! {"_id": self.id()}).await
    }

    async fn delete_from_id(
        id: &ObjectId,
        col: &Collection<Self>,
    ) -> mongodb::error::Result<DeleteResult> {
        col.delete_one(doc! {"_id": id}).await
    }

    async fn update(&self, col: &Collection<Self>) -> mongodb::error::Result<UpdateResult> {
        col.replace_one(doc! {"_id": self.id()}, self).await
    }
}
