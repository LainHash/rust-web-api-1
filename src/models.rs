use serde::{Deserialize, Serialize};

#[derive(Serialize, Clone)]
pub struct Book {
    pub id: u32,
    pub title: String,
    pub status: String,
    pub description: String,
}

#[derive(Deserialize)]
pub struct CreateBook {
    pub title: String,
    pub status: String,
    pub description: String,
}

#[derive(Deserialize)]
pub struct EditBook {
    pub title: Option<String>,
    pub status: Option<String>,
    pub description: Option<String>,
}

#[derive(Deserialize)]
pub struct BookQuery {
    pub status: Option<String>,
    pub q: Option<String>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}
