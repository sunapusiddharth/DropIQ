use actix_web::{web, HttpResponse, get, post, put, delete};
use crate::error::AppError;
use crate::models::file::{CreateFileRequest, UpdateFileRequest, MoveFileRequest};
use crate::services::file_service::FileService;
use crate::utils::auth::AuthenticatedUser;
use uuid::Uuid;

#[post("/api/files")]
async fn create_file(
    data: web::Json<CreateFileRequest>,
    user: AuthenticatedUser,
    file_service: web::Data<FileService>,
) -> Result<HttpResponse, AppError> {
    let file = file_service.create_file(user.id, data.into_inner()).await?;
    Ok(HttpResponse::Created().json(file))
}

#[get("/api/files/{file_id}")]
async fn get_file(
    path: web::Path<Uuid>,
    user: AuthenticatedUser,
    file_service: web::Data<FileService>,
) -> Result<HttpResponse, AppError> {
    let file_id = path.into_inner();
    let file = file_service.get_file(file_id, user.id).await?;
    Ok(HttpResponse::Ok().json(file))
}

#[get("/api/files")]
async fn list_files(
    query: web::Query<web::Json<Option<Uuid>>>,
    user: AuthenticatedUser,
    file_service: web::Data<FileService>,
) -> Result<HttpResponse, AppError> {
    let parent_id = query.into_inner();
    let files = file_service.list_files(user.id, parent_id, 1, 50).await?;
    Ok(HttpResponse::Ok().json(files))
}

#[put("/api/files/{file_id}")]
async fn update_file(
    path: web::Path<Uuid>,
    data: web::Json<UpdateFileRequest>,
    user: AuthenticatedUser,
    file_service: web::Data<FileService>,
) -> Result<HttpResponse, AppError> {
    let file_id = path.into_inner();
    let file = file_service.update_file(file_id, user.id, data.into_inner()).await?;
    Ok(HttpResponse::Ok().json(file))
}

#[delete("/api/files/{file_id}")]
async fn delete_file(
    path: web::Path<Uuid>,
    user: AuthenticatedUser,
    file_service: web::Data<FileService>,
) -> Result<HttpResponse, AppError> {
    let file_id = path.into_inner();
    file_service.delete_file(file_id, user.id).await?;
    Ok(HttpResponse::NoContent().finish())
}

#[post("/api/files/move")]
async fn move_files(
    data: web::Json<MoveFileRequest>,
    user: AuthenticatedUser,
    file_service: web::Data<FileService>,
) -> Result<HttpResponse, AppError> {
    file_service.move_files(user.id, data.into_inner()).await?;
    Ok(HttpResponse::Ok().finish())
}

pub fn init_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(create_file)
        .service(get_file)
        .service(list_files)
        .service(update_file)
        .service(delete_file)
        .service(move_files);
}