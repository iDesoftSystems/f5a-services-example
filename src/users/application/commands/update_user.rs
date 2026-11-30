use sea_orm::{ActiveValue, IntoActiveModel};
use validator::Validate;

use crate::shared::error::ApiError;
use crate::users::persistence::uow::{UnitOfWork, UnitOfWorkFactory};

#[derive(Validate)]
pub struct UpdateUserCommand {
    pub user_id: i32,
    #[validate(length(
        min = 3,
        max = 100,
        message = "Username must be between 3 and 100 characters long"
    ))]
    pub username: String,

    pub disabled: bool,

    #[validate(length(
        min = 3,
        max = 100,
        message = "name must be between 3 and 100 characters long"
    ))]
    pub name: String,

    #[validate(email(message = "Email address is not valid"))]
    pub email: String,

    #[validate(url(message = "Website URL is not valid"))]
    pub website: String,

    #[validate(range(min = 18, max = 100, message = "Age must be between 18 and 100"))]
    pub age: u8,
}

pub struct UpdateUserCommandHandler {
    pub uow_factory: UnitOfWorkFactory,
}

impl UpdateUserCommandHandler {
    pub async fn handle(self, command: UpdateUserCommand) -> Result<(), ApiError> {
        command.validate()?;

        let uow = self.uow_factory.begin().await?;

        let user_repo = uow.user_repository();

        let user_model = user_repo
            .find_by_id(command.user_id)
            .await?
            .ok_or(ApiError::NotFound)?;

        let mut user_am = user_model.into_active_model();
        user_am.username = ActiveValue::Set(command.username);
        user_am.disabled = ActiveValue::Set(command.disabled.into());
        user_am.name = ActiveValue::Set(command.name);
        user_am.email = ActiveValue::Set(command.email);
        user_am.website = ActiveValue::Set(command.website);
        user_am.age = ActiveValue::Set(command.age);

        user_repo.update(user_am).await?;

        uow.commit().await?;

        tracing::info!(user_id = command.user_id, "updated user");

        Ok(())
    }
}
