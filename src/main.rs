use std::collections::HashMap;

use axum::{
    Json, Router,
    extract::{Path, Query},
    http::StatusCode,
    routing::get,
};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Clone)]
pub struct Book {
    id: u32,
    title: String,
    status: String,
    description: String,
}

#[derive(Deserialize)]
pub struct CreateBook {
    title: String,
    status: String,
    description: String,
}

#[derive(Deserialize)]
pub struct EditBook {
    title: String,
    status: String,
    description: String,
}

fn book(id: u32, title: &str, status: &str, description: &str) -> Book {
    Book {
        id,
        title: title.to_string(),
        status: status.to_string(),
        description: description.to_string(),
    }
}

fn seed_books() -> Vec<Book> {
    vec![
        book(
            1,
            "Clean Code",
            "available",
            "Nguyên tắc viết code sạch, dễ đọc và dễ bảo trì.",
        ),
        book(
            2,
            "The Pragmatic Programmer",
            "borrowed",
            "Các thói quen và tư duy thực tế của lập trình viên giỏi.",
        ),
        book(
            3,
            "Design Patterns",
            "available",
            "23 mẫu thiết kế hướng đối tượng kinh điển của Gang of Four.",
        ),
        book(
            4,
            "Refactoring",
            "available",
            "Cách cải thiện cấu trúc code hiện có mà không đổi hành vi.",
        ),
        book(
            5,
            "Code Complete",
            "reserved",
            "Cẩm nang toàn diện về xây dựng phần mềm chất lượng cao.",
        ),
        book(
            6,
            "The Rust Programming Language",
            "available",
            "Sách chính thức hướng dẫn học Rust từ cơ bản đến nâng cao.",
        ),
        book(
            7,
            "Programming Rust",
            "borrowed",
            "Đi sâu vào hệ thống kiểu, ownership và concurrency trong Rust.",
        ),
        book(
            8,
            "Rust in Action",
            "available",
            "Học Rust qua các dự án lập trình hệ thống thực tế.",
        ),
        book(
            9,
            "Designing Data-Intensive Applications",
            "available",
            "Nền tảng thiết kế hệ thống dữ liệu phân tán và có khả năng mở rộng.",
        ),
        book(
            10,
            "Introduction to Algorithms",
            "borrowed",
            "Giáo trình thuật toán và cấu trúc dữ liệu (CLRS).",
        ),
        book(
            11,
            "Operating System Concepts",
            "available",
            "Giáo trình hệ điều hành: tiến trình, bộ nhớ, tập tin, đồng bộ.",
        ),
        book(
            12,
            "Computer Networking: A Top-Down Approach",
            "available",
            "Mạng máy tính tiếp cận từ tầng ứng dụng xuống tầng vật lý.",
        ),
        book(
            13,
            "Database System Concepts",
            "reserved",
            "Kiến thức nền tảng về cơ sở dữ liệu quan hệ và SQL.",
        ),
        book(
            14,
            "Domain-Driven Design",
            "available",
            "Mô hình hóa phần mềm xoay quanh nghiệp vụ cốt lõi.",
        ),
        book(
            15,
            "Clean Architecture",
            "borrowed",
            "Nguyên tắc tổ chức kiến trúc phần mềm tách biệt và linh hoạt.",
        ),
        book(
            16,
            "You Don't Know JS Yet",
            "available",
            "Đào sâu cơ chế hoạt động bên trong của JavaScript.",
        ),
        book(
            17,
            "Learning React",
            "available",
            "Xây dựng giao diện web hiện đại với React và hooks.",
        ),
        book(
            18,
            "Pro ASP.NET Core",
            "borrowed",
            "Phát triển Web API và ứng dụng web với ASP.NET Core.",
        ),
        book(
            19,
            "The Mythical Man-Month",
            "available",
            "Các bài học kinh điển về quản lý dự án phần mềm.",
        ),
        book(
            20,
            "Cracking the Coding Interview",
            "reserved",
            "189 bài phỏng vấn lập trình kèm lời giải và chiến lược.",
        ),
    ]
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/api/books", get(list_books).post(create_book))
        .route(
            "/api/books/{id}",
            get(get_book).put(edit_book).delete(remove_book),
        );

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("Server running http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    "Server is alive!"
}

async fn health() -> &'static str {
    "Server is healthy."
}

async fn list_books() -> Json<Vec<Book>> {
    Json(seed_books())
}

async fn create_book() -> &'static str {
    "Book created successfully."
}

async fn get_book(Path(id): Path<u32>) -> String {
    format!("Book {} retrieved successfully.", id)
}

async fn edit_book(Path(id): Path<u32>) -> String {
    format!("Book {} edited successfully.", id)
}

async fn remove_book(Path(id): Path<u32>) -> String {
    format!("Book {} removed successfully.", id)
}
