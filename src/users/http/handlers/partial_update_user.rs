use crate::shared::context::AppContext;
use crate::shared::error::ApiError;
use crate::shared::response::ProblemDetails;
use crate::users::application::commands;
use crate::users::application::commands::PartialUpdateUserCommand;
use crate::users::http::om::PartialUserParams;
use crate::users::persistence::uow::UnitOfWorkFactory;
use axum::Json;
use axum::extract::{Path, State};
use axum::response::NoContent;
use std::sync::Arc;

#[utoipa::path(
    patch,
    path = "/api/users/{user_id}",
    tag = "user",
    summary = "Partially update a user",
    description = r#"
## Use Case
Partially updates an existing user. Only provide fields that need to be changed.
"#,
    params(
        ("user_id"=i32, Path, description = "The unique identifier of the user to update")
    ),
    responses(
        (status = NO_CONTENT, description = "User updated successfully"),
        (status = BAD_REQUEST, body = ProblemDetails, description = "Invalid request body or validation error"),
        (status = INTERNAL_SERVER_ERROR, description = "Internal server error"),
    )
)]
#[tracing::instrument(skip(ctx))]
pub async fn partial_update_user(
    State(ctx): State<AppContext>,
    Path(user_id): Path<i32>,
    Json(payload): Json<PartialUserParams>,
) -> Result<NoContent, ApiError> {
    let command = PartialUpdateUserCommand {
        user_id,
        username: payload.username,
        disabled: payload.disabled,
        name: payload.name,
        email: payload.email,
        website: payload.website,
        age: payload.age,
    };

    commands::PartialUpdateUserCommandHandler {
        uow_factory: UnitOfWorkFactory::new(Arc::clone(&ctx.conn)),
    }
    .handle(command)
    .await?;

    Ok(NoContent)
}
