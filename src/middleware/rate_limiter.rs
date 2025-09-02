use actix_web::{
    dev::{Service, ServiceRequest, ServiceResponse, Transform},
    Error, HttpMessage,
};
use futures_util::future::LocalBoxFuture;
use governor::{clock::DefaultClock, DefaultKeyedRateLimiter, Quota};
use std::{num::NonZeroU32, rc::Rc, time::Duration};

pub struct RateLimiter {
    limiter: Rc<DefaultKeyedRateLimiter<String>>,
}

impl RateLimiter {
    pub fn new(requests_per_minute: u32) -> Self {
        let quota = Quota::with_period(Duration::from_secs(60))
            .unwrap()
            .allow_burst(NonZeroU32::new(requests_per_minute).unwrap());

        let limiter = DefaultKeyedRateLimiter::<String, DefaultClock>::new(quota);

        Self {
            limiter: Rc::new(limiter),
        }
    }
}

impl<S, B> Transform<S, ServiceRequest> for RateLimiter
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = RateLimitMiddleware<S>;
    type Future = futures_util::future::Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        futures_util::future::ok(RateLimitMiddleware {
            service: Rc::new(service),
            limiter: self.limiter.clone(),
        })
    }
}

pub struct RateLimitMiddleware<S> {
    service: Rc<S>,
    limiter: Rc<DefaultKeyedRateLimiter<String>>,
}

impl<S, B> Service<ServiceRequest> for RateLimitMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(
        &self,
        ctx: &mut core::task::Context<'_>,
    ) -> std::task::Poll<Result<(), Self::Error>> {
        self.service.poll_ready(ctx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let service = self.service.clone();
        let limiter = self.limiter.clone();

        // Get user ID from extensions (set by auth middleware)
        let user_id = req.extensions().get::<String>().cloned();

        Box::pin(async move {
            if let Some(user_id) = user_id {
                if limiter.check_key(&user_id).is_err() {
                    return Err(actix_web::Error::from(
                        crate::error::AppError::RateLimitExceeded(
                            "Too many requests. Please try again later.".to_string(),
                        ),
                    ));
                }
            }

            service.call(req).await
        })
    }
}
