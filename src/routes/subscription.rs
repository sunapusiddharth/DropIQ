use actix_web::{web, HttpResponse, get, post, put, delete};
use crate::error::AppError;
use crate::models::subscription::{CreateSubscriptionRequest, UpdateSubscriptionRequest};
use crate::services::payment_service::PaymentService;
use crate::utils::auth::AuthenticatedUser;
use uuid::Uuid;

#[post("/api/subscriptions")]
async fn create_subscription(
    data: web::Json<CreateSubscriptionRequest>,
    user: AuthenticatedUser,
    payment_service: web::Data<PaymentService>,
) -> Result<HttpResponse, AppError> {
    let subscription = payment_service.create_subscription(user.id, data.into_inner()).await?;
    Ok(HttpResponse::Created().json(subscription))
}

#[get("/api/subscriptions/{subscription_id}")]
async fn get_subscription(
    path: web::Path<Uuid>,
    user: AuthenticatedUser,
    payment_service: web::Data<PaymentService>,
) -> Result<HttpResponse, AppError> {
    let subscription_id = path.into_inner();
    // Implementation to get subscription
    Ok(HttpResponse::Ok().json("subscription"))
}

#[get("/api/subscriptions")]
async fn list_subscriptions(
    user: AuthenticatedUser,
    payment_service: web::Data<PaymentService>,
) -> Result<HttpResponse, AppError> {
    // Implementation to list user subscriptions
    Ok(HttpResponse::Ok().json(vec![]))
}

#[put("/api/subscriptions/{subscription_id}")]
async fn update_subscription(
    path: web::Path<Uuid>,
    data: web::Json<UpdateSubscriptionRequest>,
    user: AuthenticatedUser,
    payment_service: web::Data<PaymentService>,
) -> Result<HttpResponse, AppError> {
    let subscription_id = path.into_inner();
    // Implementation to update subscription
    Ok(HttpResponse::Ok().json("updated"))
}

#[delete("/api/subscriptions/{subscription_id}")]
async fn cancel_subscription(
    path: web::Path<Uuid>,
    user: AuthenticatedUser,
    payment_service: web::Data<PaymentService>,
) -> Result<HttpResponse, AppError> {
    let subscription_id = path.into_inner();
    let subscription = payment_service.cancel_subscription(subscription_id).await?;
    Ok(HttpResponse::Ok().json(subscription))
}

#[post("/api/webhooks/razorpay")]
async fn razorpay_webhook(
    payload: web::Json<serde_json::Value>,
    req: actix_web::HttpRequest,
    payment_service: web::Data<PaymentService>,
) -> Result<HttpResponse, AppError> {
    let signature = req.headers().get("X-Razorpay-Signature")
        .ok_or_else(|| AppError::BadRequest("Missing signature".to_string()))?
        .to_str()?;
    
    let event_type = req.headers().get("X-Razorpay-Event")
        .ok_or_else(|| AppError::BadRequest("Missing event type".to_string()))?
        .to_str()?;
    
    payment_service.handle_webhook(event_type, payload.into_inner()).await?;
    
    Ok(HttpResponse::Ok().finish())
}

pub fn init_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(create_subscription)
        .service(get_subscription)
        .service(list_subscriptions)
        .service(update_subscription)
        .service(cancel_subscription)
        .service(razorpay_webhook);
}