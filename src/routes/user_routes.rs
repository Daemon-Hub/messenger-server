use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
};
use serde::Deserialize;
use validator::Validate;

use crate::{
    app_state::AppState,
    dto::{CreateUserDto, PaginatedResponse, UpdateUserDto, UserResponse},
    services::UserService,
};

#[derive(Debug, Deserialize)]
pub struct PaginationParams {
    pub page: Option<u64>,
    pub per_page: Option<u64>,
}

// CREATE - Создать пользователя
pub async fn create_user(
    State(state): State<AppState>,
    Json(user_data): Json<CreateUserDto>,
) -> Result<Json<UserResponse>, (StatusCode, String)> {
    if let Err(err) = user_data.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("Validation error: {:?}", err),
        ));
    }

    match UserService::create_user(&state.db, user_data).await {
        Ok(user) => Ok(Json(user)),
        Err(err) => Err((StatusCode::INTERNAL_SERVER_ERROR, err.to_string())),
    }
}

// READ - Получить всех пользователей
pub async fn get_users(
    State(state): State<AppState>,
    Query(pagination): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<UserResponse>>, (StatusCode, String)> {
    let page = pagination.page.unwrap_or(1);
    let per_page = pagination.per_page.unwrap_or(10);

    match UserService::get_all_users(&state.db, page, per_page).await {
        Ok((users, total)) => Ok(Json(PaginatedResponse {
            data: users,
            total,
            page,
            per_page,
        })),
        Err(err) => Err((StatusCode::INTERNAL_SERVER_ERROR, err.to_string())),
    }
}

// READ - Получить пользователя по ID
pub async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<UserResponse>, (StatusCode, String)> {
    match UserService::get_user_by_id(&state.db, id).await {
        Ok(Some(user)) => Ok(Json(user)),
        Ok(None) => Err((StatusCode::NOT_FOUND, "User not found".to_string())),
        Err(err) => Err((StatusCode::INTERNAL_SERVER_ERROR, err.to_string())),
    }
}

// UPDATE - Обновить пользователя
pub async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Json(user_data): Json<UpdateUserDto>,
) -> Result<Json<UserResponse>, (StatusCode, String)> {
    // Валидация
    if let Err(err) = user_data.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("Validation error: {:?}", err),
        ));
    }

    match UserService::update_user(&state.db, id, user_data).await {
        Ok(Some(user)) => Ok(Json(user)),
        Ok(None) => Err((StatusCode::NOT_FOUND, "User not found".to_string())),
        Err(err) => Err((StatusCode::INTERNAL_SERVER_ERROR, err.to_string())),
    }
}

// DELETE - Удалить пользователя
pub async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<StatusCode, (StatusCode, String)> {
    match UserService::delete_user(&state.db, id).await {
        Ok(true) => Ok(StatusCode::NO_CONTENT),
        Ok(false) => Err((StatusCode::NOT_FOUND, "User not found".to_string())),
        Err(err) => Err((StatusCode::INTERNAL_SERVER_ERROR, err.to_string())),
    }
}

// Поиск пользователей по имени
pub async fn search_users(
    State(state): State<AppState>,
    Query(params): Query<SearchParams>,
) -> Result<Json<Vec<UserResponse>>, (StatusCode, String)> {
    match UserService::search_users(&state.db, &params.q).await {
        Ok(users) => Ok(Json(users)),
        Err(err) => Err((StatusCode::INTERNAL_SERVER_ERROR, err.to_string())),
    }
}

#[derive(Debug, Deserialize)]
pub struct SearchParams {
    pub q: String,
}

pub fn user_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(create_user).get(get_users))
        .route("/search", get(search_users))
        .route("/{id}", get(get_user).put(update_user).delete(delete_user))
}
