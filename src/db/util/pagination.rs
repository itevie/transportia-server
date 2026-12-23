use serde::Serialize;
use sqlx::{PgPool, Postgres, QueryBuilder};
use sqlx::postgres::PgRow;
use crate::db::resource::photo::photo_def::Photo;

/// The API responses
#[derive(Serialize)]
pub struct PaginatedResponse<T> {
    pub current_page: i64,
    pub total_count: i64,
    pub items: Vec<T>,
}

impl<T> PaginatedResponse<T> {
    pub fn replace_with<U>(&self, items: Vec<U>) -> PaginatedResponse<U> {
        PaginatedResponse {
            current_page: self.current_page,
            total_count: self.total_count,
            items,
        }
    }
}

/// The SQL response which will be turned into the above with a function
#[derive(sqlx::FromRow)]
pub struct PaginatedSqlResponse<T> {
    #[sqlx(flatten)]
    pub(crate) data: T,
    pub(crate) total_count: i64,
}

/// Parse Vec<PaginatedSqlResponse> into PaginatedResponses
pub fn parse_paginated_response<T>(responses: Vec<PaginatedSqlResponse<T>>, offset: Option<i64>, page_length: i64) -> PaginatedResponse<T> {
    let total_count = responses
        .first()
        .map(|result| result.total_count)
        .unwrap_or(0);

    PaginatedResponse {
        current_page: offset.unwrap_or(0) / page_length + 1,
        total_count,
        items: responses.into_iter().map(|result| result.data).collect(),
    }
}

/// Util for fetching from the db using the builder and parsing it
pub async fn fetch_paginated<T>(
    mut builder: QueryBuilder<Postgres>,
    pool: &PgPool,
    offset: Option<i64>,
    page_length: i64,
) -> sqlx::Result<PaginatedResponse<T>>
where
    T: for<'r> sqlx::FromRow<'r, PgRow> + Send + Unpin,
{
    let results = builder
        .build_query_as::<PaginatedSqlResponse<T>>()
        .fetch_all(pool)
        .await
        .map_err(|e| {
            println!("SQLx error: {e:#?}");
            e
        })?;

    Ok(parse_paginated_response(results, offset, page_length))
}