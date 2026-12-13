use sea_orm_migration::{prelude::*, schema::*};

pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table("devlog")
                    .if_not_exists()
                    .col(uuid_uni("devlog").auto_increment())
                    .col(string("title"))
                    .col(string("content"))
                    .col(date_time("created_date"))
                    .col(date_time_null("updated_date"))
                    .col(boolean("removed").default(false))
                    .to_owned())
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .truncate_table(
                Table::truncate()
                    .table("devlog")
                    .to_owned())
            .await
    }
}
