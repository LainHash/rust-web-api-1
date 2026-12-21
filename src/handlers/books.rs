use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};

use crate::{
    models::{Book, BookQuery, CreateBook, EditBook},
    state::AppState,
};

pub async fn get_all(
    State(state): State<AppState>,
    Query(query): Query<BookQuery>,
) -> Json<Vec<Book>> {
    let books = state.books.lock().expect("books mutex poisoned");

    let status = query.status.filter(|s| !s.is_empty());
    let keyword = query.q.filter(|s| !s.is_empty()).map(|s| s.to_lowercase());

    let iter = books
        .iter()
        .filter(|b| {
            status
                .as_ref()
                .is_none_or(|s| b.status.eq_ignore_ascii_case(s))
        })
        .filter(|b| {
            keyword.as_ref().is_none_or(|kw| {
                b.title.to_lowercase().contains(kw) || b.description.to_lowercase().contains(kw)
            })
        })
        .skip(query.offset.unwrap_or(0));

    let result: Vec<Book> = match query.limit {
        Some(limit) => iter.take(limit).cloned().collect(),
        None => iter.cloned().collect(),
    };

    Json(result)
}

pub async fn create(
    State(state): State<AppState>,
    Json(payload): Json<CreateBook>,
) -> (StatusCode, Json<Book>) {
    let id = {
        let mut next_id = state.next_id.lock().expect("next_id mutex poisoned");
        let current = *next_id;
        *next_id += 1;
        current
    };

    let book = Book {
        id,
        title: payload.title,
        status: payload.status,
        description: payload.description,
    };

    let mut books = state.books.lock().expect("books mutex poisoned");
    books.push(book.clone());

    (StatusCode::CREATED, Json(book))
}

pub async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<u32>,
) -> Result<Json<Book>, StatusCode> {
    let books = state.books.lock().expect("books mutex poisoned");
    books
        .iter()
        .find(|b| b.id == id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<u32>,
    Json(payload): Json<EditBook>,
) -> Result<Json<Book>, StatusCode> {
    let mut books = state.books.lock().expect("books mutex poisoned");
    let Some(book) = books.iter_mut().find(|b| b.id == id) else {
        return Err(StatusCode::NOT_FOUND);
    };

    if let Some(title) = payload.title {
        book.title = title;
    }
    if let Some(status) = payload.status {
        book.status = status;
    }
    if let Some(description) = payload.description {
        book.description = description;
    }

    Ok(Json(book.clone()))
}

pub async fn remove(State(state): State<AppState>, Path(id): Path<u32>) -> StatusCode {
    let mut books = state.books.lock().expect("books mutex poisoned");
    if let Some(pos) = books.iter().position(|b| b.id == id) {
        books.remove(pos);
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}
