use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(User::Table)
                    .if_not_exists()
                    .col(pk_auto(User::Id))
                    .col(string_len(User::Name, 200))
                    .col(string_len_uniq(User::Username, 100))
                    .col(string_len_uniq(User::Email, 200))
                    .col(string(User::Website))
                    .col(tiny_unsigned(User::Age))
                    .col(string(User::Password))
                    .col(boolean(User::Disabled))
                    .col(date_time(User::CreatedAt))
                    .col(integer(User::CreatorId))
                    .index(Index::create().col(User::CreatorId))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(User::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum User {
    Table,
    Id,
    Name,
    Username,
    Email,
    Website,
    Age,
    Password,
    Disabled,
    CreatedAt,
    CreatorId,
}
