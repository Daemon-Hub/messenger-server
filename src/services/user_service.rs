use crate::dto::{CreateUserDto, UpdateUserDto, UserResponse};
use crate::models::{prelude::*, user};
use chrono::Utc;
use sea_orm::*;

pub struct UserService;

impl UserService {
    // CREATE - Создать пользователя
    pub async fn create_user(
        conn: &DatabaseConnection,
        user_data: CreateUserDto,
    ) -> Result<UserResponse, DbErr> {
        let transaction = conn.begin().await?;

        let user = UserModel {
            username: ActiveValue::Set(user_data.username),
            email: ActiveValue::Set(user_data.email),
            password: ActiveValue::Set(user_data.password), // TODO: хешировать пароль
            ..Default::default()
        };

        let user = user.insert(conn).await?;

        transaction.commit().await?;

        Ok(UserResponse {
            id: user.id,
            username: user.username,
            email: user.email,
            created_at: chrono::DateTime::from_naive_utc_and_offset(user.created_at.unwrap(), Utc),
        })
    }

    // READ - Получить всех пользователей с пагинацией
    pub async fn get_all_users(
        conn: &DatabaseConnection,
        page: u64,
        per_page: u64,
    ) -> Result<(Vec<UserResponse>, u64), DbErr> {
        let paginator = UserEntity::find()
            .order_by_asc(user::Column::Id)
            .paginate(conn, per_page);

        let total = paginator.num_items().await?;
        let users = paginator.fetch_page(page - 1).await?;

        let user_responses = users
            .into_iter()
            .map(|user| UserResponse {
                id: user.id,
                username: user.username,
                email: user.email,
                created_at: chrono::DateTime::from_naive_utc_and_offset(
                    user.created_at.unwrap(),
                    Utc,
                ),
            })
            .collect();

        Ok((user_responses, total))
    }

    // READ - Получить пользователя по ID
    pub async fn get_user_by_id(
        conn: &DatabaseConnection,
        id: i32,
    ) -> Result<Option<UserResponse>, DbErr> {
        let user = UserEntity::find_by_id(id).one(conn).await?;

        match user {
            Some(user) => Ok(Some(UserResponse {
                id: user.id,
                username: user.username,
                email: user.email,
                created_at: chrono::DateTime::from_naive_utc_and_offset(
                    user.created_at.unwrap(),
                    Utc,
                ),
            })),
            None => Ok(None),
        }
    }

    // READ - Получить пользователя по email
    // pub async fn get_user_by_email(
    //     conn: &DatabaseConnection,
    //     email: &str,
    // ) -> Result<Option<UserResponse>, DbErr> {
    //     let user = User::find()
    //         .filter(user::Column::Email.eq(email))
    //         .one(conn)
    //         .await?;

    //     match user {
    //         Some(user) => Ok(Some(UserResponse {
    //             id: user.id,
    //             username: user.username,
    //             email: user.email,
    //             created_at: chrono::DateTime::from_naive_utc_and_offset(
    //                 user.created_at.unwrap(),
    //                 Utc,
    //             ),
    //         })),
    //         None => Ok(None),
    //     }
    // }

    // UPDATE - Обновить пользователя
    pub async fn update_user(
        conn: &DatabaseConnection,
        id: i32,
        user_data: UpdateUserDto,
    ) -> Result<Option<UserResponse>, DbErr> {
        let user = UserEntity::find_by_id(id).one(conn).await?;

        match user {
            Some(user) => {
                let mut user: UserModel = user.into();

                if let Some(username) = user_data.username {
                    user.username = ActiveValue::Set(username);
                }

                if let Some(email) = user_data.email {
                    user.email = ActiveValue::Set(email);
                }

                let user = user.update(conn).await?;

                Ok(Some(UserResponse {
                    id: user.id,
                    username: user.username,
                    email: user.email,
                    created_at: chrono::DateTime::from_naive_utc_and_offset(
                        user.created_at.unwrap(),
                        Utc,
                    ),
                }))
            }
            None => Ok(None),
        }
    }

    // DELETE - Удалить пользователя
    pub async fn delete_user(conn: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
        let result = UserEntity::delete_by_id(id).exec(conn).await?;

        Ok(result.rows_affected > 0)
    }

    // Поиск пользователей по имени
    pub async fn search_users(
        conn: &DatabaseConnection,
        query: &str,
    ) -> Result<Vec<UserResponse>, DbErr> {
        let users = UserEntity::find()
            .filter(user::Column::Username.contains(query))
            .all(conn)
            .await?;

        let user_responses = users
            .into_iter()
            .map(|user| UserResponse {
                id: user.id,
                username: user.username,
                email: user.email,
                created_at: chrono::DateTime::from_naive_utc_and_offset(
                    user.created_at.unwrap(),
                    Utc,
                ),
            })
            .collect();

        Ok(user_responses)
    }
}
